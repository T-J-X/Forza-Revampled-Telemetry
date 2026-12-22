//! UDP telemetry engine: receives Forza "Data Out" packets and publishes the latest one.
//!
//! There is no queue. Each receive thread blocks in `recv_from`, decodes the 324-byte packet,
//! stamps it with the receive [`Instant`], swaps it into an `ArcSwap` and calls the notifier
//! (the render thread's `unpark`). Readers always see the newest packet; older ones are dropped.
use std::io;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use arc_swap::ArcSwap;

use crate::capture::PacketTap;
use crate::config::TelemetryPorts;
use crate::shift_learn::{LearnedRevs, ShiftLearner, ShiftPointsHandle};
use crate::telemetry::{decode, FH6TelemetryData, PACKET_LEN};
use crate::trip::{TripComputer, TripTotals};

/// How long a stream may be silent before it counts as stale (menus, pause, alt-tab).
pub const STALE_AFTER: Duration = Duration::from_millis(250);

/// How often a blocked receive wakes to check for shutdown.
const RECV_TIMEOUT: Duration = Duration::from_millis(100);

/// The port whose packets are being published keeps the stream until it has been silent this
/// long; until then the other port's packets are dropped. Senders such as `mock-udp` send the
/// same datagram to both ports, and publishing both copies would double every packet and, when
/// one receive thread lags, alternate old and new values. Well under [`STALE_AFTER`].
const SOURCE_SWITCH_AFTER: Duration = Duration::from_millis(50);

/// Called after every published packet.
pub type PacketNotify = Arc<dyn Fn() + Send + Sync>;

/// One decoded packet plus when it arrived.
#[derive(Debug, Clone, PartialEq)]
pub struct TelemetryFrame {
    /// The decoded packet.
    pub data: FH6TelemetryData,
    /// When `recv_from` returned this packet. `None` for the empty frame before any packet.
    pub received_at: Option<Instant>,
    /// 1 for the first packet, then +1 per published packet; 0 means "no packet yet".
    pub seq: u64,
    /// When the current `IsRaceOn == 1` stretch began, if racing.
    pub race_resumed_at: Option<Instant>,
    /// What the receive thread has learned of this car's revs ([`crate::shift_learn`]); all zeros
    /// for a synthetic frame (the OSD dyno), which never reaches the learner.
    pub learned: LearnedRevs,
    /// The trip in this car up to this packet ([`crate::trip`]).
    pub trip: TripTotals,
}

impl TelemetryFrame {
    /// The frame readers see before any packet has arrived.
    pub fn empty() -> Self {
        Self {
            data: FH6TelemetryData::default(),
            received_at: None,
            seq: 0,
            race_resumed_at: None,
            learned: LearnedRevs::default(),
            trip: TripTotals::default(),
        }
    }

    /// Time since this packet arrived, or `None` if there has been no packet.
    pub fn age(&self, now: Instant) -> Option<Duration> {
        self.received_at.map(|t| now.saturating_duration_since(t))
    }

    /// True when no packet has arrived for [`STALE_AFTER`] (or ever).
    pub fn is_stale(&self, now: Instant) -> bool {
        self.age(now).is_none_or(|age| age > STALE_AFTER)
    }

    /// Racing (`IsRaceOn == 1`) with a fresh stream.
    pub fn is_driving_active(&self, now: Instant) -> bool {
        self.data.is_race_on == 1 && !self.is_stale(now)
    }

    /// Milliseconds since racing resumed, or 0 when not driving.
    pub fn time_since_driving_resumed_ms(&self, now: Instant) -> f64 {
        match (self.is_driving_active(now), self.race_resumed_at) {
            (true, Some(t)) => now.saturating_duration_since(t).as_secs_f64() * 1000.0,
            _ => 0.0,
        }
    }
}

/// Why the engine could not start.
#[derive(Debug, thiserror::Error)]
pub enum UdpError {
    /// No listening port could be bound.
    #[error("could not bind telemetry port {port}")]
    Bind {
        /// The primary port that failed.
        port: u16,
        /// The underlying error.
        #[source]
        source: io::Error,
    },
    /// A receive thread could not be spawned.
    #[error("spawning telemetry thread")]
    Spawn(#[source] io::Error),
}

/// Cheap, cloneable, lock-free read handle to the latest packet.
#[derive(Clone)]
pub struct TelemetryReader {
    latest: Arc<ArcSwap<TelemetryFrame>>,
}

impl std::fmt::Debug for TelemetryReader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TelemetryReader")
            .field("seq", &self.latest.load().seq)
            .finish()
    }
}

impl Default for TelemetryReader {
    fn default() -> Self {
        Self::new()
    }
}

impl TelemetryReader {
    /// A reader holding the empty frame. Hand it to [`TelemetryEngine::with_reader`] so a
    /// restarted engine (new ports) keeps publishing where existing readers look.
    pub fn new() -> Self {
        Self {
            latest: Arc::new(ArcSwap::from_pointee(TelemetryFrame::empty())),
        }
    }

    /// The newest frame. One atomic increment; no lock, no allocation.
    pub fn latest(&self) -> Arc<TelemetryFrame> {
        self.latest.load_full()
    }

    /// Publishes a frame directly. Used by tests and by synthetic sources such as the dyno.
    pub fn publish(&self, frame: TelemetryFrame) {
        self.latest.store(Arc::new(frame));
    }
}

/// Shared state of the receive threads. Only the UDP threads lock it; readers never do.
#[derive(Debug, Default)]
struct ReceiveState {
    /// The port the published stream comes from (see [`SOURCE_SWITCH_AFTER`]).
    source: Option<u16>,
    last_received: Option<Instant>,
    seq: u64,
    race_resumed_at: Option<Instant>,
    was_racing: bool,
    /// Learns each car's cut and shift points from the published packets (zero allocation).
    learner: ShiftLearner,
    /// Counts the trip from the published packets, shown or not (zero allocation).
    trip: TripComputer,
}

impl ReceiveState {
    /// Builds the next frame for a packet received on `port`, or `None` if another port owns
    /// the stream. Every packet from the owning port is published, identical or not, so a
    /// paused game's repeated packets and pause flips all go through (and are forwarded).
    fn next_frame(&mut self, port: u16, data: FH6TelemetryData, now: Instant) -> Option<TelemetryFrame> {
        let source_live = self
            .last_received
            .is_some_and(|t| now.saturating_duration_since(t) < SOURCE_SWITCH_AFTER);
        match self.source {
            Some(source) if source != port && source_live => return None,
            _ => self.source = Some(port),
        }
        let stream_was_live = self
            .last_received
            .is_some_and(|t| now.saturating_duration_since(t) <= STALE_AFTER);
        let racing = data.is_race_on == 1;
        if racing && !(self.was_racing && stream_was_live) {
            self.race_resumed_at = Some(now);
        } else if !racing {
            self.race_resumed_at = None;
        }
        self.was_racing = racing;
        self.last_received = Some(now);
        self.seq += 1;
        let learned = self.learner.update(&data);
        let trip = self.trip.update(&data);
        Some(TelemetryFrame {
            data,
            received_at: Some(now),
            seq: self.seq,
            race_resumed_at: self.race_resumed_at,
            learned,
            trip,
        })
    }
}

/// Owns the receive threads. Dropping it stops them.
pub struct TelemetryEngine {
    ports: TelemetryPorts,
    reader: TelemetryReader,
    notify: Option<PacketNotify>,
    tap: Option<PacketTap>,
    shift_store: Option<ShiftPointsHandle>,
    running: Arc<AtomicBool>,
    threads: Vec<thread::JoinHandle<()>>,
    bound: Vec<u16>,
}

impl std::fmt::Debug for TelemetryEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TelemetryEngine")
            .field("ports", &self.ports)
            .field("bound", &self.bound)
            .finish_non_exhaustive()
    }
}

impl TelemetryEngine {
    /// An engine for the given ports. Nothing is bound until [`TelemetryEngine::start`].
    pub fn new(ports: TelemetryPorts) -> Self {
        Self::with_reader(ports, TelemetryReader::new())
    }

    /// An engine that publishes into an existing reader.
    pub fn with_reader(ports: TelemetryPorts, reader: TelemetryReader) -> Self {
        Self {
            ports,
            reader,
            notify: None,
            tap: None,
            shift_store: None,
            running: Arc::new(AtomicBool::new(false)),
            threads: Vec::new(),
            bound: Vec::new(),
        }
    }

    /// Sets the callback run after each published packet (typically `Thread::unpark`).
    #[must_use]
    pub fn with_notify(mut self, notify: PacketNotify) -> Self {
        self.notify = Some(notify);
        self
    }

    /// Records every published packet through `tap` (`--capture-packets`; [`crate::capture`]).
    /// The receive thread only copies the packet into the tap's queue; it never waits on the disk.
    #[must_use]
    pub fn with_tap(mut self, tap: Option<PacketTap>) -> Self {
        self.tap = tap;
        self
    }

    /// Starts each car's revs learner from its stored table in `store` (`data/shift_points.json`;
    /// [`crate::shift_learn`]). Without it, every car starts unlearned.
    #[must_use]
    pub fn with_shift_store(mut self, store: Option<ShiftPointsHandle>) -> Self {
        self.shift_store = store;
        self
    }

    /// Binds the primary (required) and fallback (optional) ports and starts receiving.
    ///
    /// # Errors
    /// [`UdpError::Bind`] if the primary port cannot be bound, [`UdpError::Spawn`] if a thread
    /// cannot be started. On error nothing is left running or bound, so `start` can simply be
    /// called again. Calling `start` on a running engine is a no-op.
    pub fn start(&mut self) -> Result<(), UdpError> {
        if self.running.swap(true, Ordering::SeqCst) {
            return Ok(());
        }
        let result = self.start_threads();
        if result.is_err() {
            // Stop any thread that did start (it drops its socket) and clear the bound ports.
            self.shutdown();
            self.bound.clear();
        }
        result
    }

    fn start_threads(&mut self) -> Result<(), UdpError> {
        let primary = bind(self.ports.primary, self.ports.all_interfaces).map_err(|source| UdpError::Bind {
            port: self.ports.primary,
            source,
        })?;
        let mut sockets = vec![(self.ports.primary, primary)];
        if let Some(port) = self.ports.fallback {
            match bind(port, self.ports.all_interfaces) {
                Ok(sock) => sockets.push((port, sock)),
                Err(err) => tracing::warn!(port, error = %err, "fallback telemetry port not bound"),
            }
        }
        let forward = match self.ports.forward {
            Some(port) => UdpSocket::bind(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0))
                .map(|sock| Some((sock, SocketAddr::from((Ipv4Addr::LOCALHOST, port)))))
                .unwrap_or_else(|err| {
                    tracing::warn!(port, error = %err, "telemetry forwarding disabled");
                    None
                }),
            None => None,
        };
        let forward = Arc::new(forward);
        let state = Arc::new(Mutex::new(ReceiveState {
            learner: ShiftLearner::with_store(self.shift_store.clone()),
            // An engine restarted on new ports goes on with the trip: the reader still holds the
            // last frame of the old one.
            trip: TripComputer::resume(self.reader.latest().trip),
            ..ReceiveState::default()
        }));

        for (port, socket) in sockets {
            let ctx = ReceiveContext {
                port,
                socket,
                state: Arc::clone(&state),
                latest: Arc::clone(&self.reader.latest),
                forward: Arc::clone(&forward),
                notify: self.notify.clone(),
                tap: self.tap.clone(),
                running: Arc::clone(&self.running),
            };
            let handle = thread::Builder::new()
                .name(format!("fh6-udp-{port}"))
                .spawn(move || ctx.run())
                .map_err(UdpError::Spawn)?;
            self.threads.push(handle);
            self.bound.push(port);
        }
        tracing::info!(ports = ?self.bound, forward = ?self.ports.forward, "telemetry engine started");
        Ok(())
    }

    /// A lock-free read handle for other threads.
    pub fn reader(&self) -> TelemetryReader {
        self.reader.clone()
    }

    /// The newest frame.
    pub fn latest(&self) -> Arc<TelemetryFrame> {
        self.reader.latest()
    }

    /// The ports that were actually bound.
    pub fn bound_ports(&self) -> &[u16] {
        &self.bound
    }

    /// The ports this engine was configured with.
    pub fn ports(&self) -> TelemetryPorts {
        self.ports
    }

    /// Stops and joins the receive threads (each wakes within [`RECV_TIMEOUT`]).
    pub fn shutdown(&mut self) {
        self.running.store(false, Ordering::SeqCst);
        for handle in self.threads.drain(..) {
            let _ = handle.join();
        }
    }
}

impl Drop for TelemetryEngine {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn bind(port: u16, all_interfaces: bool) -> io::Result<UdpSocket> {
    // Loopback by default: Forza's Data Out targets 127.0.0.1 and loopback needs no firewall rule.
    let ip = if all_interfaces {
        Ipv4Addr::UNSPECIFIED
    } else {
        Ipv4Addr::LOCALHOST
    };
    let sock = UdpSocket::bind(SocketAddrV4::new(ip, port))?;
    sock.set_read_timeout(Some(RECV_TIMEOUT))?;
    Ok(sock)
}

struct ReceiveContext {
    port: u16,
    socket: UdpSocket,
    state: Arc<Mutex<ReceiveState>>,
    latest: Arc<ArcSwap<TelemetryFrame>>,
    forward: Arc<Option<(UdpSocket, SocketAddr)>>,
    notify: Option<PacketNotify>,
    tap: Option<PacketTap>,
    running: Arc<AtomicBool>,
}

impl ReceiveContext {
    fn run(self) {
        // Larger than a packet so oversized datagrams are seen (and rejected) whole.
        let mut buf = [0u8; 2048];
        while self.running.load(Ordering::Relaxed) {
            match self.socket.recv_from(&mut buf) {
                Ok((len, _src)) if len == PACKET_LEN => {
                    let now = Instant::now();
                    self.handle_packet(&buf[..len], now);
                }
                Ok(_) => {}
                Err(err) if matches!(err.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => {}
                // ConnectionReset is reported on Windows after an ICMP port-unreachable from a
                // previous forward; the socket stays usable.
                Err(err) if err.kind() == io::ErrorKind::ConnectionReset => {}
                Err(err) => {
                    tracing::warn!(error = %err, "telemetry receive failed");
                    thread::sleep(RECV_TIMEOUT);
                }
            }
        }
    }

    fn handle_packet(&self, bytes: &[u8], now: Instant) {
        let Ok(data) = decode(bytes) else { return };
        {
            // ReceiveState is consistent after every call, so a poisoned lock is still usable.
            let mut state = self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let Some(frame) = state.next_frame(self.port, data, now) else {
                return;
            };
            // Stored under the lock so `seq` only ever increases for readers.
            self.latest.store(Arc::new(frame));
        }
        if let Some(notify) = &self.notify {
            notify();
        }
        if let Some(tap) = &self.tap {
            tap.offer(bytes);
        }
        if let Some((sock, addr)) = self.forward.as_ref() {
            let _ = sock.send_to(bytes, addr);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn packet(race_on: i32, ts: u32) -> FH6TelemetryData {
        FH6TelemetryData {
            is_race_on: race_on,
            timestamp_ms: ts,
            ..FH6TelemetryData::default()
        }
    }

    #[test]
    fn empty_frame_is_stale_and_not_driving() {
        let frame = TelemetryFrame::empty();
        let now = Instant::now();
        assert!(frame.is_stale(now));
        assert!(!frame.is_driving_active(now));
        assert_eq!(frame.time_since_driving_resumed_ms(now), 0.0);
    }

    const PRIMARY: u16 = 8000;
    const FALLBACK: u16 = 5500;

    #[test]
    fn copy_from_second_port_is_dropped() {
        let mut state = ReceiveState::default();
        let t0 = Instant::now();
        assert!(state.next_frame(PRIMARY, packet(1, 100), t0).is_some());
        assert!(state
            .next_frame(FALLBACK, packet(1, 100), t0 + Duration::from_millis(1))
            .is_none());
        let next = state
            .next_frame(PRIMARY, packet(1, 116), t0 + Duration::from_millis(16))
            .expect("the owning port is published");
        assert_eq!(next.seq, 2);
    }

    #[test]
    fn lagging_second_port_cannot_reorder_the_stream() {
        let mut state = ReceiveState::default();
        let t0 = Instant::now();
        let ms = |n| t0 + Duration::from_millis(n);
        assert!(state.next_frame(PRIMARY, packet(1, 1), ms(0)).is_some());
        assert!(state.next_frame(PRIMARY, packet(1, 2), ms(16)).is_some());
        // The fallback thread delivers its copy of packet 1 late: an older value, dropped.
        assert!(state.next_frame(FALLBACK, packet(1, 1), ms(20)).is_none());
        let third = state.next_frame(PRIMARY, packet(1, 3), ms(33)).expect("frame");
        assert_eq!((third.seq, third.data.timestamp_ms), (3, 3));
    }

    #[test]
    fn identical_packets_from_one_port_are_all_published() {
        // A paused game repeats the same packet; each one is real and must be forwarded.
        let mut state = ReceiveState::default();
        let t0 = Instant::now();
        for n in 0..4u64 {
            let frame = state.next_frame(PRIMARY, packet(0, 500), t0 + Duration::from_millis(16 * n));
            assert_eq!(frame.map(|f| f.seq), Some(n + 1));
        }
    }

    #[test]
    fn pause_flip_with_same_timestamp_is_not_dropped() {
        let mut state = ReceiveState::default();
        let t0 = Instant::now();
        assert!(state.next_frame(PRIMARY, packet(1, 500), t0).is_some());
        let paused = state.next_frame(PRIMARY, packet(0, 500), t0 + Duration::from_millis(2));
        assert!(paused.is_some(), "IsRaceOn changed, so it is a new packet");
    }

    #[test]
    fn other_port_takes_over_when_the_source_goes_quiet() {
        let mut state = ReceiveState::default();
        let t0 = Instant::now();
        assert!(state.next_frame(PRIMARY, packet(1, 1), t0).is_some());
        assert!(state
            .next_frame(FALLBACK, packet(1, 2), t0 + Duration::from_millis(30))
            .is_none());
        let switched = state.next_frame(FALLBACK, packet(1, 3), t0 + Duration::from_millis(60));
        assert!(switched.is_some(), "the primary was silent for 60 ms");
        assert!(state
            .next_frame(PRIMARY, packet(1, 3), t0 + Duration::from_millis(61))
            .is_none());
    }

    #[test]
    fn failed_start_leaves_nothing_running_and_can_retry() {
        // Hold the port so the first start fails to bind.
        let blocker = UdpSocket::bind("127.0.0.1:0").expect("blocker bind");
        let port = blocker.local_addr().expect("blocker addr").port();
        let mut engine = TelemetryEngine::new(TelemetryPorts {
            primary: port,
            fallback: None,
            forward: None,
            all_interfaces: false,
        });
        assert!(matches!(engine.start(), Err(UdpError::Bind { .. })));
        assert!(engine.bound_ports().is_empty());
        drop(blocker);
        engine.start().expect("the retry binds once the port is free");
        assert_eq!(engine.bound_ports(), &[port]);
        engine.shutdown();
    }

    #[test]
    fn race_resume_is_tracked() {
        let mut state = ReceiveState::default();
        let t0 = Instant::now();
        let f1 = state.next_frame(PRIMARY, packet(1, 1), t0).expect("frame");
        assert_eq!(f1.race_resumed_at, Some(t0));
        let f2 = state
            .next_frame(PRIMARY, packet(1, 2), t0 + Duration::from_millis(16))
            .expect("frame");
        assert_eq!(f2.race_resumed_at, Some(t0), "continuous racing keeps the resume time");
        let f3 = state
            .next_frame(PRIMARY, packet(0, 3), t0 + Duration::from_millis(32))
            .expect("frame");
        assert_eq!(f3.race_resumed_at, None);
        let t4 = t0 + Duration::from_millis(48);
        let f4 = state.next_frame(PRIMARY, packet(1, 4), t4).expect("frame");
        assert_eq!(f4.race_resumed_at, Some(t4));
        assert!(f4.is_driving_active(t4 + Duration::from_millis(10)));
        assert!(
            !f4.is_driving_active(t4 + Duration::from_millis(300)),
            "stale after 250 ms"
        );
    }

    #[test]
    fn every_published_packet_counts_towards_the_trip_and_a_second_copy_does_not() {
        let mut state = ReceiveState::default();
        let t0 = Instant::now();
        let mut trip = TripTotals::default();
        for n in 0..=100u32 {
            let data = FH6TelemetryData {
                speed_ms: 20.0,
                ..packet(1, 1_000 + 10 * n)
            };
            let at = t0 + Duration::from_millis(u64::from(10 * n));
            let copy = data.clone();
            trip = state.next_frame(PRIMARY, data, at).expect("published").trip;
            assert!(state.next_frame(FALLBACK, copy, at).is_none());
        }
        assert!((trip.distance_m - 20.0).abs() < 1e-6, "20 m/s for a second: {trip:?}");
        assert!((trip.driving_s - 1.0).abs() < 1e-6, "{trip:?}");
    }

    #[test]
    fn an_engine_restarted_on_new_ports_goes_on_with_the_trip() {
        let so_far = TripTotals {
            car_ordinal: 0,
            distance_m: 1_200.0,
            driving_s: 60.0,
            peak_power_w: 300_000.0,
        };
        let reader = TelemetryReader::new();
        reader.publish(TelemetryFrame {
            trip: so_far,
            ..TelemetryFrame::empty()
        });
        // An OS-chosen free port, so the test does not depend on a running game.
        let probe = UdpSocket::bind("127.0.0.1:0").expect("probe bind");
        let port = probe.local_addr().expect("probe addr").port();
        drop(probe);
        let mut engine = TelemetryEngine::with_reader(
            TelemetryPorts {
                primary: port,
                fallback: None,
                forward: None,
                all_interfaces: false,
            },
            reader,
        );
        engine.start().expect("engine starts");
        let mut pkt = [0u8; PACKET_LEN];
        pkt[0..4].copy_from_slice(&1i32.to_le_bytes());
        pkt[4..8].copy_from_slice(&42u32.to_le_bytes());
        pkt[256..260].copy_from_slice(&30.0f32.to_le_bytes());
        let sender = UdpSocket::bind("127.0.0.1:0").expect("sender bind");
        sender.send_to(&pkt, ("127.0.0.1", port)).expect("send");
        let deadline = Instant::now() + Duration::from_secs(2);
        while engine.latest().seq == 0 && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(2));
        }
        let frame = engine.latest();
        assert_eq!((frame.seq, frame.trip), (1, so_far));
        engine.shutdown();
    }

    #[test]
    fn engine_receives_and_notifies() {
        use std::sync::atomic::AtomicUsize;
        // Bind to an OS-chosen free port to keep the test independent of a running game.
        let probe = UdpSocket::bind("127.0.0.1:0").expect("probe bind");
        let port = probe.local_addr().expect("probe addr").port();
        drop(probe);

        let hits = Arc::new(AtomicUsize::new(0));
        let notify: PacketNotify = {
            let hits = Arc::clone(&hits);
            Arc::new(move || {
                hits.fetch_add(1, Ordering::SeqCst);
            })
        };
        let mut engine = TelemetryEngine::new(TelemetryPorts {
            primary: port,
            fallback: None,
            forward: None,
            all_interfaces: false,
        })
        .with_notify(notify);
        engine.start().expect("engine starts");

        let mut pkt = [0u8; PACKET_LEN];
        pkt[0..4].copy_from_slice(&1i32.to_le_bytes());
        pkt[4..8].copy_from_slice(&42u32.to_le_bytes());
        pkt[256..260].copy_from_slice(&30.0f32.to_le_bytes());
        let sender = UdpSocket::bind("127.0.0.1:0").expect("sender bind");
        sender.send_to(&pkt, ("127.0.0.1", port)).expect("send");

        let deadline = Instant::now() + Duration::from_secs(2);
        // The frame is stored before the notifier runs, so wait for both.
        while (engine.latest().seq == 0 || hits.load(Ordering::SeqCst) == 0) && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(2));
        }
        let frame = engine.latest();
        assert_eq!(frame.seq, 1);
        assert_eq!(frame.data.timestamp_ms, 42);
        assert_eq!(frame.data.speed_ms, 30.0);
        assert_eq!(hits.load(Ordering::SeqCst), 1);
        engine.shutdown();
    }
}
