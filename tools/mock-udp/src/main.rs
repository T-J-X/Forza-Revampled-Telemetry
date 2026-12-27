use std::net::UdpSocket;

use fh6_core::shift_sim::{SimCar, SimDrive, SimScript};
use fh6_core::telemetry::encode;
use std::time::{Duration, Instant};

const PACKET_SIZE: usize = 324;

#[allow(clippy::too_many_arguments)]
fn build_packet(
    is_race_on: i32,
    timestamp_ms: u32,
    engine_max_rpm: f32,
    engine_idle_rpm: f32,
    current_engine_rpm: f32,
    accel_x: f32,
    accel_y: f32,
    accel_z: f32,
    vel_x: f32,
    vel_y: f32,
    vel_z: f32,
    car_ordinal: i32,
    drivetrain_type: i32,
    speed_ms: f32,
    power_watts: f32,
    boost_psi: f32,
    accel: u8,
    brake: u8,
    clutch: u8,
    handbrake: u8,
    gear: u8,
    steer: i8,
) -> [u8; PACKET_SIZE] {
    let mut buf = [0u8; PACKET_SIZE];
    buf[0..4].copy_from_slice(&is_race_on.to_le_bytes());
    buf[4..8].copy_from_slice(&timestamp_ms.to_le_bytes());
    buf[8..12].copy_from_slice(&engine_max_rpm.to_le_bytes());
    buf[12..16].copy_from_slice(&engine_idle_rpm.to_le_bytes());
    buf[16..20].copy_from_slice(&current_engine_rpm.to_le_bytes());
    buf[20..24].copy_from_slice(&accel_x.to_le_bytes());
    buf[24..28].copy_from_slice(&accel_y.to_le_bytes());
    buf[28..32].copy_from_slice(&accel_z.to_le_bytes());
    buf[32..36].copy_from_slice(&vel_x.to_le_bytes());
    buf[36..40].copy_from_slice(&vel_y.to_le_bytes());
    buf[40..44].copy_from_slice(&vel_z.to_le_bytes());
    buf[212..216].copy_from_slice(&car_ordinal.to_le_bytes());
    buf[224..228].copy_from_slice(&drivetrain_type.to_le_bytes());
    buf[256..260].copy_from_slice(&speed_ms.to_le_bytes());
    buf[260..264].copy_from_slice(&power_watts.to_le_bytes());
    buf[284..288].copy_from_slice(&boost_psi.to_le_bytes());
    buf[315] = accel;
    buf[316] = brake;
    buf[317] = clutch;
    buf[318] = handbrake;
    buf[319] = gear;
    buf[320] = steer as u8;
    buf
}

fn send_packet(sock: &UdpSocket, pkt: &[u8], ip: &str, port: u16) -> std::io::Result<()> {
    let addr = format!("{}:{}", ip, port);
    sock.send_to(pkt, addr)?;
    Ok(())
}

fn scenario_bmw_m4_cs(t: f32, ordinal: i32) -> [u8; PACKET_SIZE] {
    let cycle = (t % 8.0) / 8.0;
    let gear = (1.0 + cycle * 6.0).floor() as u8;
    let rpm_ratio = ((t * 3.0).sin() + 1.0) / 2.0;
    let current_rpm = 800.0 + rpm_ratio * (7600.0 - 800.0);
    let speed = 10.0 + cycle * 65.0;
    let accel = (150.0 + 105.0 * rpm_ratio).clamp(0.0, 255.0) as u8;
    let steer = (30.0 * (t * 1.5).sin()) as i8;
    build_packet(
        1,
        0,
        7600.0,
        800.0,
        current_rpm,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        ordinal,
        1,
        speed,
        120000.0 + rpm_ratio * 380000.0,
        5.0 + rpm_ratio * 18.0,
        accel,
        0,
        0,
        0,
        gear,
        steer,
    )
}

fn scenario_ferrari_sf90(t: f32, ordinal: i32) -> [u8; PACKET_SIZE] {
    let speed = 15.0 + (t * 10.0) % 80.0;
    let gear = ((1.0 + speed / 15.0).floor()).min(8.0) as u8;
    let current_rpm = 1500.0 + (t * 2000.0) % 6500.0;
    build_packet(
        1,
        0,
        8000.0,
        1000.0,
        current_rpm,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        ordinal,
        2,
        speed,
        735000.0,
        20.0,
        255,
        0,
        0,
        0,
        gear,
        0,
    )
}

fn scenario_rimac_nevera(t: f32, ordinal: i32) -> [u8; PACKET_SIZE] {
    let speed = (5.0 + t * 12.0).min(115.0);
    let power = (100000.0 + t * 150000.0).min(1400000.0);
    build_packet(
        1, 0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, ordinal, 2, speed, power, 0.0, 255, 0, 0, 0, 1, 0,
    )
}

fn scenario_high_rpm_swap(t: f32, ordinal: i32) -> [u8; PACKET_SIZE] {
    let phase = (t % 4.0) / 4.0;
    let current_rpm = 1200.0 + phase * (11500.0 - 1200.0);
    let gear = (((t / 4.0).floor() as i32 % 6) + 1) as u8;
    build_packet(
        1,
        0,
        11500.0,
        1200.0,
        current_rpm,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        0.0,
        ordinal,
        1,
        45.0,
        0.0,
        0.0,
        0,
        0,
        0,
        0,
        gear,
        0,
    )
}

fn scenario_camera_sync(t: f32, ordinal: i32) -> [u8; PACKET_SIZE] {
    let steer = (127.0 * (t * 4.0).sin()) as i8;
    let lateral_g = 25.0 * (t * 4.0).sin();
    build_packet(
        1, 0, 7600.0, 800.0, 5500.0, lateral_g, 2.0, 0.0, 0.0, 0.0, 0.0, ordinal, 1, 0.0, 0.0, 0.0, 0, 0, 0, 0, 0,
        steer,
    )
}

fn scenario_watchdog_drop(_t: f32, ordinal: i32) -> [u8; PACKET_SIZE] {
    build_packet(
        1, 0, 0.0, 0.0, 4000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, ordinal, 1, 30.0, 0.0, 0.0, 0, 0, 0, 0, 3, 0,
    )
}

fn scenario_night_tunnel(t: f32, ordinal: i32) -> [u8; PACKET_SIZE] {
    let rpm = 4000.0 + 3000.0 * (t * 2.0).sin();
    build_packet(
        1, 0, 0.0, 0.0, rpm, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, ordinal, 1, 35.0, 0.0, 0.0, 0, 0, 0, 0, 3, 0,
    )
}

/// Racing for 4 s, then paused in the menu (`IsRaceOn = 0`) for 4 s, repeating.
/// Exercises the overlay's hide-on-pause rule.
fn scenario_menu_pause(t: f32, ordinal: i32) -> [u8; PACKET_SIZE] {
    let mut pkt = scenario_bmw_m4_cs(t, ordinal);
    let racing = (t % 8.0) < 4.0;
    pkt[0..4].copy_from_slice(&i32::from(racing).to_le_bytes());
    pkt
}

/// A parked car: race on, standing still in first gear, engine at idle (800 rpm with a 20 rpm
/// lope, well under the OLED care's 1100 rpm revving floor) and no pedals. Nothing keeps the
/// dash awake, so after 30 s the OLED idle dim turns it down: the bench's dimmed-frame row.
fn scenario_parked(t: f32, ordinal: i32) -> [u8; PACKET_SIZE] {
    let rpm = 800.0 + 20.0 * (t * 2.0).sin();
    build_packet(
        1, 0, 7600.0, 800.0, rpm, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, ordinal, 1, 0.0, 0.0, 0.0, 0, 0, 0, 0, 1, 0,
    )
}

/// A car-aware revs scenario (`sim_<car>` with `--sim-script pull|sweeps|cruise`): the engine and
/// gearbox model of `fh6_core::shift_sim`, the cars of rev-limiter spec 5.5 item 8
/// (`sim_na_screamer`, `sim_turbo_plateau`, `sim_diesel_governed`, `sim_hybrid_11k`,
/// `sim_ev_single`, `sim_display_gap`). The drive starts again when its script ends. `--ordinal`
/// is ignored: each model car has its own.
fn sim_drive(scenario: &str, script: &str) -> Option<SimDrive> {
    let car = SimCar::by_name(scenario.strip_prefix("sim_")?)?;
    Some(SimDrive::new(car, sim_script_of(script)))
}

fn sim_script_of(script: &str) -> SimScript {
    match script {
        "sweeps" => SimScript::Sweeps { repeats: 6 },
        "cruise" => SimScript::Cruise,
        _ => SimScript::Pull,
    }
}

/// Where the car starts (x, y, z in metres), away from the world's origin as the game's cars are.
/// The road is flat.
const START: [f64; 3] = [-1200.0, 150.0, 3400.0];
/// The bend of full lock (1/m: an 8 m radius) and the lateral acceleration the tyres hold (m/s²).
const FULL_LOCK: f64 = 0.125;
const GRIP: f64 = 10.8;

/// The car's place in the world, driven along by each packet's own speed and steering. It is the
/// only thing the packets carry of the path: their heading and yaw rate stay zero.
struct Path {
    x: f64,
    z: f64,
    /// Radians, positive to the right; straight ahead is +z.
    heading: f64,
}

impl Path {
    fn new() -> Self {
        Self {
            x: START[0],
            z: START[2],
            heading: 0.0,
        }
    }

    /// Moves the car on by `dt` seconds of `pkt` and writes where it is into the packet (bytes
    /// 244 to 255). A paused game stands still.
    fn drive(&mut self, pkt: &mut [u8; PACKET_SIZE], dt: f32) {
        let float = |at: usize| f64::from(f32::from_le_bytes([pkt[at], pkt[at + 1], pkt[at + 2], pkt[at + 3]]));
        if pkt[0..4] != [0; 4] {
            let speed = float(256).max(0.0);
            // The bend the wheel asks for, or as much of it as the tyres hold.
            let asked = FULL_LOCK * f64::from(i8::from_le_bytes([pkt[320]])) / 127.0 * speed * speed;
            let sideways = GRIP * (asked / GRIP).tanh();
            let step = f64::from(dt);
            self.heading += sideways / speed.max(1.0) * step;
            self.x += speed * self.heading.sin() * step;
            self.z += speed * self.heading.cos() * step;
        }
        for (at, metres) in [(244, self.x), (248, START[1]), (252, self.z)] {
            pkt[at..at + 4].copy_from_slice(&(metres as f32).to_le_bytes());
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut scenario = "bmw_m4_cs";
    let mut port: u16 = 8000;
    let mut fallback_port: u16 = 5500;
    let mut forward_port: u16 = 0;
    let mut ip = "127.0.0.1";
    let mut duration: f32 = 10.0;
    let mut rate_hz: f32 = 60.0;
    let mut once = false;
    let mut race_on: Option<i32> = None;
    let mut ordinal: i32 = 4122;
    let mut sim_script = String::from("pull");
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--scenario" if i + 1 < args.len() => {
                scenario = &args[i + 1];
                i += 1;
            }
            "--port" if i + 1 < args.len() => {
                port = args[i + 1].parse().unwrap_or(port);
                i += 1;
            }
            "--fallback-port" if i + 1 < args.len() => {
                fallback_port = args[i + 1].parse().unwrap_or(fallback_port);
                i += 1;
            }
            "--forward-port" if i + 1 < args.len() => {
                forward_port = args[i + 1].parse().unwrap_or(forward_port);
                i += 1;
            }
            "--ip" if i + 1 < args.len() => {
                ip = &args[i + 1];
                i += 1;
            }
            "--duration" if i + 1 < args.len() => {
                duration = args[i + 1].parse().unwrap_or(duration);
                i += 1;
            }
            "--rate-hz" if i + 1 < args.len() => {
                rate_hz = args[i + 1].parse().unwrap_or(rate_hz);
                i += 1;
            }
            "--ordinal" if i + 1 < args.len() => {
                ordinal = args[i + 1].parse().unwrap_or(ordinal);
                i += 1;
            }
            "--sim-script" if i + 1 < args.len() => {
                sim_script = args[i + 1].clone();
                i += 1;
            }
            "--race-on" if i + 1 < args.len() => {
                race_on = args[i + 1].parse().ok();
                i += 1;
            }
            "--once" => {
                once = true;
            }
            _ => {}
        }
        i += 1;
    }

    let sock = match UdpSocket::bind("0.0.0.0:0") {
        Ok(sock) => sock,
        Err(e) => {
            eprintln!("[FH6 Mock UDP] cannot bind a UDP socket: {e}");
            std::process::exit(1);
        }
    };
    let interval = Duration::from_secs_f32(1.0 / rate_hz.max(1.0));
    let mut sim = sim_drive(scenario, &sim_script);
    let mut path = Path::new();
    let start = Instant::now();
    let mut last_t = 0.0;
    let mut sent = 0usize;

    println!(
        "[FH6 Mock UDP] scenario={} -> {}:{} / {} @ {}Hz for {}s",
        scenario, ip, port, fallback_port, rate_hz, duration
    );

    loop {
        let t = start.elapsed().as_secs_f32();
        if t > duration && !once {
            break;
        }
        let ts_ms = start.elapsed().as_millis() as u32;
        let sim_packet = sim.as_mut().and_then(|drive| {
            let dt = interval.as_secs_f32();
            drive.step(dt).or_else(|| {
                *drive = SimDrive::new(*drive.car(), sim_script_of(&sim_script));
                drive.step(dt)
            })
        });
        let pkt = match (sim_packet, scenario) {
            (Some(p), _) => encode(&p),
            (None, scenario) => match scenario {
                "bmw_m4_cs" => scenario_bmw_m4_cs(t, ordinal),
                "ferrari_sf90" => scenario_ferrari_sf90(t, ordinal),
                "rimac_nevera" => scenario_rimac_nevera(t, ordinal),
                "high_rpm_swap" => scenario_high_rpm_swap(t, ordinal),
                "camera_sync" => scenario_camera_sync(t, ordinal),
                "watchdog_drop" => scenario_watchdog_drop(t, ordinal),
                "night_tunnel" => scenario_night_tunnel(t, ordinal),
                "menu_pause" => scenario_menu_pause(t, ordinal),
                "parked" => scenario_parked(t, ordinal),
                _ => scenario_bmw_m4_cs(t, ordinal),
            },
        };
        // build with timestamp (a model car keeps its own clock, which its speeds follow)
        let mut pkt_mut = pkt;
        if sim.is_none() {
            pkt_mut[4..8].copy_from_slice(&ts_ms.to_le_bytes());
        }
        if let Some(flag) = race_on {
            pkt_mut[0..4].copy_from_slice(&flag.to_le_bytes());
        }
        // The path follows the clock the packet's speed follows.
        path.drive(
            &mut pkt_mut,
            if sim.is_some() {
                interval.as_secs_f32()
            } else {
                t - last_t
            },
        );
        last_t = t;
        let _ = send_packet(&sock, &pkt_mut, ip, port);
        if fallback_port != port {
            let _ = send_packet(&sock, &pkt_mut, ip, fallback_port);
        }
        if forward_port > 0 {
            let _ = send_packet(&sock, &pkt_mut, ip, forward_port);
        }
        sent += 1;
        if once {
            break;
        }
        std::thread::sleep(interval);
    }
    println!("[FH6 Mock UDP] Completed. Sent {} packets.", sent);
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_core::telemetry::decode;

    const DT: f32 = 1.0 / 60.0;

    /// The places (x, z) of `scenario` over `seconds`, as the overlay decodes them.
    fn driven(scenario: fn(f32, i32) -> [u8; PACKET_SIZE], seconds: f32) -> Vec<(f32, f32)> {
        let mut path = Path::new();
        (0..=(seconds / DT) as u32)
            .map(|i| {
                let mut pkt = scenario(i as f32 * DT, 4122);
                path.drive(&mut pkt, if i == 0 { 0.0 } else { DT });
                let data = decode(&pkt).expect("a whole packet");
                assert_eq!(data.position_y, 150.0);
                (data.position_x, data.position_z)
            })
            .collect()
    }

    #[test]
    fn the_car_goes_as_far_as_its_speed_says() {
        let way = driven(scenario_bmw_m4_cs, 8.0);
        assert_eq!(way[0], (-1200.0, 3400.0));
        for (i, step) in way.windows(2).enumerate() {
            let speed = decode(&scenario_bmw_m4_cs((i + 1) as f32 * DT, 4122))
                .expect("a whole packet")
                .speed_ms;
            let gone = (step[1].0 - step[0].0).hypot(step[1].1 - step[0].1);
            assert!((gone - speed * DT).abs() < 2.0e-3, "step {i}: {gone} m at {speed} m/s");
        }
    }

    #[test]
    fn the_wheel_bends_the_path_and_straight_ahead_is_z() {
        // This scenario steers to the right for its first two seconds, then to the left.
        let way = driven(scenario_bmw_m4_cs, 3.0);
        assert!(way[120].0 > -1200.0 + 2.0, "right is +x: {:?}", way[120]);
        assert!(way[120].1 > 3400.0 + 20.0, "ahead is +z: {:?}", way[120]);
        // These cars drive straight on.
        for (x, _) in driven(scenario_ferrari_sf90, 3.0) {
            assert_eq!(x, -1200.0);
        }
    }

    #[test]
    fn a_car_that_stands_or_is_paused_stays_where_it_is() {
        assert!(driven(scenario_parked, 2.0).iter().all(|p| *p == (-1200.0, 3400.0)));
        let paused = driven(scenario_menu_pause, 7.0);
        assert_ne!(paused[0], paused[239]);
        assert!(paused[240..].iter().all(|p| *p == paused[239]), "from the pause on");
    }
}
