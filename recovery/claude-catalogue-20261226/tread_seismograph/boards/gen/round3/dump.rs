#![allow(dead_code)]
#[path = "C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/dash-tread-seismograph-82d52e/crates/fh6-clusters/src/clusters/tread_seismograph/quarter_car.rs"]
mod quarter_car;
#[path = "C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/dash-tread-seismograph-82d52e/crates/fh6-clusters/src/clusters/tread_seismograph/record.rs"]
mod record;
#[path = "C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/dash-tread-seismograph-82d52e/crates/fh6-clusters/src/clusters/tread_seismograph/road.rs"]
mod road;
#[path = "C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/dash-tread-seismograph-82d52e/crates/fh6-clusters/src/clusters/tread_seismograph/motion.rs"]
mod motion;
use fh6_core::FH6TelemetryData;
use record::{Drive, Mark, Record, Wheel, BINS};
/// The records of 12 s of driving over the review road, as JSON for the board.
fn main() {
    // name, mph, g_lat, g_long, throttle, brake, slip deg, end of the run (m before the road's end), lifts (s before the end), air (m before the end, from, to)
    let runs: &[(&str, f32, f32, f32, u8, u8, f32, f32, &[f32], Option<[f32; 2]>)] = &[
        ("A", 92.0, 0.05, 0.05, 70, 0, 0.0, 17.0, &[0.62, 1.9], None),
        ("B", 71.0, 0.95, 0.35, 235, 0, 2.0, 36.5, &[1.1, 2.6], None),
        ("C", 58.0, -0.35, 0.6, 255, 0, 3.0, 62.0, &[1.6, 3.3], None),
        ("D", 129.0, 0.05, 0.3, 255, 0, 0.0, 66.0, &[0.55, 1.6], Some([75.0, 69.0])),
        ("E", 64.0, -1.0, -0.8, 0, 190, 4.0, 5.0, &[1.9], None),
        ("F", 74.0, -0.96, -0.58, 76, 158, 27.0, 0.0, &[1.3, 2.9], None),
        ("U", 103.0, 0.0, 0.1, 0, 0, 0.0, 0.0, &[0.05, 2.1], None),
        ("P", 88.0, 0.0, 0.0, 80, 0, 0.0, 0.0, &[1.0, 2.4], None),
    ];
    let dt = 1.0 / 60.0;
    println!("{{");
    for (n, (name, mph, gl, ga, thr, brk, slip, end, lifts, air)) in runs.iter().enumerate() {
        let v = mph / 2.236_936_3;
        let mut r = Record::new();
        let frames = 720;
        for i in (0..=frames).rev() {
            let to_go = i as f32 * v * dt + end;
            // the manoeuvre builds up over the last 1.2 s, as a driver would
            let k = (1.0 - i as f32 * dt / 1.2).clamp(0.0, 1.0);
            let k = k * k * (3.0 - 2.0 * k);
            let s = (slip * k).to_radians();
            let mut t = FH6TelemetryData {
                speed_ms: if *name == "C" { v - 6.0 * i as f32 * dt * 0.0 } else { v },
                velocity_x: v * s.sin(), velocity_z: v * s.cos(),
                acceleration_x: gl * k * 9.80665, acceleration_z: ga * k * 9.80665,
                accel: (f32::from(*thr) * (0.35 + 0.65 * k)) as u8, brake: (f32::from(*brk) * k) as u8,
                ..Default::default()
            };
            road::fill(&mut t, to_go);
            if *name == "C" && k > 0.55 { t.tire_slip_ratio_rl = 1.0 + 1.6 * (k - 0.5); t.tire_slip_ratio_rr = 1.0 + 1.9 * (k - 0.5); }
            if let Some(a) = air { if to_go <= a[0] && to_go > a[1] {
                t.normalized_suspension_travel_fl = 0.0; t.normalized_suspension_travel_fr = 0.0; t.normalized_suspension_travel_rl = 0.0; t.normalized_suspension_travel_rr = 0.0; } }
            let ago = i as f32 * dt;
            let lifted = lifts.iter().any(|l| ago <= *l && ago > l - 0.09);
            r.advance(&Drive { dt, speed: v, throttle: f32::from(t.accel) / 255.0, brake: f32::from(t.brake) / 255.0, lifted, wheels: Wheel::read(&t), ..Drive::default() });
        }
        print!("{}\"{name}\": {{\"notch\": {:.3}, \"wheels\": [", if n > 0 { ",\n" } else { "" }, r.since_notch());
        for w in 0..4 {
            let (swing, teeth) = r.pen(w);
            print!("{}{{\"pen\": [{swing:.4}, {teeth:.4}], \"mark\": \"{:?}\", \"bins\": [", if w > 0 { "," } else { "" }, r.mark(w));
            let mut first = true;
            for (d, b) in (0..BINS).filter_map(|a| r.bin(w, a)) {
                let k = match b.mark { Mark::Ink => 0, Mark::Kerb => 1, Mark::Spin => 2, Mark::Lock => 3, Mark::Air => 4, Mark::Lift => 5 };
                print!("{}[{d:.3},{:.4},{k},{:.3},{:.3},{}]", if first { "" } else { "," }, b.swing, b.spin, b.slide, u8::from(b.wet));
                first = false;
            }
            print!("]}}");
        }
        print!("]}}");
    }
    println!("\n}}");
}
