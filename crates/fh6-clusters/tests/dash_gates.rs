//! The dash gates every cluster in the registry plugs into, run on wgpu's no-op backend so they
//! need neither a GPU nor the GPU lock:
//!
//! - G2 and G3: each input that `docs/TELEMETRY_USAGE_MATRIX.md` lists for a dash must change
//!   its frame, and no other input may. Every registry entry has exactly one row.
//! - G5: hostile telemetry (whole packets of NaN, infinities, huge values, noise, with racing on
//!   and off; each field of a normal packet in turn at its extremes; inconsistent readings) and
//!   tiny or odd targets never put a NaN or an infinity into the frame, drop nothing, make the
//!   kit repair nothing the dash computed (`fh6_kit::math::repairs`), and never panic.
//! - Warm frames allocate nothing: after one pass through the review sequence, `update`,
//!   `animating` and `draw` make no heap allocation (AGENTS.md: no per-frame allocation).
//!   `Kit::render` is not measured here; the host CPU phase measures the whole frame on a GPU.
//! - Car-aware revs: every dash is driven through model cars' pulls (`fh6_core::shift_sim`) with a
//!   learned table or a profile (limiters from 3,400 to 24,000 rpm, a top gear, an EV with no shift
//!   cue): its frames stay finite with no repairs, and its warm frames allocate nothing.
//! - Steady limiter: held on the limiter at a standstill with one constant packet, no dash's frame
//!   changes at all in `LimiterStyle::Steady` over one second (see
//!   [`the_steady_limiter_style_never_flashes_in_any_dash`] for what that does and does not see).
//! - Face light: only the dashes listed in `common::face_light::supported` change with it, and a
//!   listed one that has shipped does (see
//!   [`the_face_light_changes_the_listed_dashes_and_no_other`]).
//! - Every dash builds and draws with no asset folder (the fallback path), hostile packets
//!   included.
//! - Charm lane: every dash's charm declaration (`common::charm::declaration`) passes CH2 of the
//!   charm spec (`docs/specs/charm.md`): a declared lane's swept hull at the clamp both ways, plus
//!   24 px, touches none of the dash's glance zones. The charm pendant's warm frames allocate
//!   nothing, and a missing or wrong sprite atlas falls back to the 2D charm.
//!
//! "Changes its frame" means the scene's fingerprint differs (`Scene::fingerprint`: every visible
//! instance, paint, clip, point, draw and mesh, bit for bit) at one of the probe's checks. A
//! probe runs a fresh build on its scenario, switches the input in for [`HOLD`] frames and back
//! out, and compares four frames (the first and last with the input, the first after it and the
//! last) with a fresh build that never saw the input. So an input that only shows while it
//! changes (a reset, a start banner) counts too. Each gate gives every dash its own work and
//! reports all failures at once; each runs on its own kits, so no gate depends on another's
//! order.
#![allow(
    clippy::expect_used,
    clippy::panic,
    reason = "test harness: a setup step that fails should stop the test with its message"
)]

use fh6_clusters::binnacle;
use fh6_clusters::catalog;
use fh6_clusters::common::{charm, face_light};
use fh6_clusters::placement;
use fh6_clusters::registry::REGISTRY;
use fh6_clusters::review::{sequence_frame, DriveContext, Driver, SEQUENCE_DT, SEQUENCE_FRAMES, STATES};
use fh6_core::shift_learn::{CarRevs, LearnedRevs, RevOverrides};
use fh6_core::shift_sim::{SimCar, SimDrive, SimScript};
use fh6_core::telemetry::{decode, encode, MAX_ABS, PACKET_LEN};
use fh6_core::{AppConfig, ClusterTheme, FH6TelemetryData, FaceLight, LimiterStyle, PowerUnit, SpeedUnit};
use fh6_kit::math::repairs;
use fh6_kit::testing::{Offscreen, OFFSCREEN_FORMAT};
use fh6_kit::{
    vec2, wgpu, Cluster, ClusterEntry, Color, FontChoice, FrameInput, Kit, Layout, Logo, Painter, Palette, Scene,
    Setup, Shape, Strobe, Tokens, View,
};
use serde_json::{Map, Value};
use std::any::Any;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::pin::pin;
use std::task::{Context, Poll, Waker};

/// The 4K target every gate draws for, except the tiny-target cases.
const TARGET: (u32, u32) = (3840, 2160);
/// Updates on the scenario before a probe switches its input in.
const LEAD: u32 = 8;
/// Updates with the input switched in (long enough for a smoothed reading to move well away).
const HOLD: u32 = 20;
/// Updates after it switches back.
const TAIL: u32 = 10;
/// The updates after which a probe's frame is fingerprinted: the first and last with the input,
/// the first after it, and the last.
const CHECKS: [u32; 4] = [LEAD, LEAD + HOLD - 1, LEAD + HOLD, LEAD + HOLD + TAIL - 1];
/// Updates before a robustness check draws a cold build.
const COLD_FRAMES: u32 = 8;
/// Failures reported per dash; the rest are counted.
const MAX_REPORTED: usize = 12;

type Change = fn(&mut FH6TelemetryData);

/// One column of the matrix: a group of packet fields and the probe values that move them.
struct Input {
    key: &'static str,
    /// The fields, as the matrix writes them (`_fr` repeats the previous field's stem).
    fields: &'static str,
    /// Each probe value is its own probe; discrete inputs get several.
    changes: &'static [Change],
}

/// Every matrix column. Together they change every field of [`FH6TelemetryData`], each probe
/// exactly its own fields (`every_telemetry_field_has_exactly_one_input`).
const INPUTS: &[Input] = &[
    Input {
        key: "race_on",
        fields: "is_race_on",
        changes: &[|t| t.is_race_on = 0],
    },
    Input {
        key: "timestamp",
        fields: "timestamp_ms",
        // An hour's jump in, and back.
        changes: &[|t| t.timestamp_ms = t.timestamp_ms.wrapping_add(3_600_000)],
    },
    Input {
        key: "rpm",
        fields: "current_engine_rpm",
        changes: &[|t| t.current_engine_rpm = 7_600.0],
    },
    Input {
        key: "max_rpm",
        fields: "engine_max_rpm",
        changes: &[|t| t.engine_max_rpm = 6_500.0],
    },
    Input {
        key: "idle_rpm",
        fields: "engine_idle_rpm",
        changes: &[|t| t.engine_idle_rpm = 1_500.0],
    },
    Input {
        key: "gear",
        fields: "gear",
        // A forward gear, reverse and neutral.
        changes: &[|t| t.gear = 2, |t| t.gear = 0, |t| t.gear = 11],
    },
    Input {
        key: "speed",
        fields: "speed_ms",
        changes: &[|t| t.speed_ms = 30.0],
    },
    Input {
        key: "throttle",
        fields: "accel",
        changes: &[|t| t.accel = 255, |t| t.accel = 64],
    },
    Input {
        key: "brake",
        fields: "brake",
        changes: &[|t| t.brake = 200],
    },
    Input {
        key: "clutch",
        fields: "clutch",
        changes: &[|t| t.clutch = 255],
    },
    Input {
        key: "handbrake",
        fields: "hand_brake",
        changes: &[|t| t.hand_brake = 255],
    },
    Input {
        key: "steer",
        fields: "steer",
        changes: &[|t| t.steer = 90, |t| t.steer = -90],
    },
    Input {
        key: "g_lat",
        fields: "acceleration_x",
        changes: &[|t| t.acceleration_x = -8.8],
    },
    Input {
        key: "g_long",
        fields: "acceleration_z",
        changes: &[|t| t.acceleration_z = -7.8],
    },
    Input {
        key: "g_vert",
        fields: "acceleration_y",
        changes: &[|t| t.acceleration_y = 4.0],
    },
    Input {
        key: "velocity",
        fields: "velocity_x, velocity_y, velocity_z",
        changes: &[|t| {
            let (s, c) = 20f32.to_radians().sin_cos();
            t.velocity_x = t.speed_ms * s;
            t.velocity_y = 1.0;
            t.velocity_z = t.speed_ms * c;
        }],
    },
    Input {
        key: "yaw_rate",
        fields: "angular_velocity_y",
        changes: &[|t| t.angular_velocity_y = 0.8],
    },
    Input {
        key: "orientation",
        fields: "yaw, pitch, roll",
        changes: &[|t| {
            t.yaw = 1.2;
            t.pitch = 0.1;
            t.roll = -0.1;
        }],
    },
    Input {
        key: "tyre_slip",
        fields: "tire_slip_angle_fl, _fr, _rl, _rr",
        changes: &[|t| {
            t.tire_slip_angle_fl = 0.15;
            t.tire_slip_angle_fr = 0.2;
            t.tire_slip_angle_rl = 0.25;
            t.tire_slip_angle_rr = 0.3;
        }],
    },
    Input {
        key: "suspension",
        fields: "normalized_suspension_travel_fl, _fr, _rl, _rr",
        changes: &[|t| {
            t.normalized_suspension_travel_fl = 0.1;
            t.normalized_suspension_travel_fr = 0.9;
            t.normalized_suspension_travel_rl = 0.3;
            t.normalized_suspension_travel_rr = 0.7;
        }],
    },
    Input {
        key: "suspension_m",
        fields: "suspension_travel_meters_fl, _fr, _rl, _rr",
        changes: &[|t| {
            t.suspension_travel_meters_fl = 0.01;
            t.suspension_travel_meters_fr = 0.09;
            t.suspension_travel_meters_rl = 0.03;
            t.suspension_travel_meters_rr = 0.07;
        }],
    },
    Input {
        key: "car_ordinal",
        fields: "car_ordinal",
        changes: &[|t| t.car_ordinal = 2_200],
    },
    Input {
        key: "drivetrain",
        fields: "drivetrain_type",
        // The review car is rear-driven (1): front and all-wheel drive.
        changes: &[|t| t.drivetrain_type = 0, |t| t.drivetrain_type = 2],
    },
    Input {
        key: "position",
        fields: "position_x, position_y, position_z",
        changes: &[|t| {
            t.position_x += 120.0;
            t.position_y += 5.0;
            t.position_z -= 340.0;
        }],
    },
    Input {
        key: "power",
        fields: "power_watts",
        changes: &[|t| t.power_watts = 250_000.0],
    },
    Input {
        key: "boost",
        fields: "boost_psi",
        changes: &[|t| t.boost_psi = 21.0],
    },
    Input {
        key: "pitch_roll_rate",
        fields: "angular_velocity_x, angular_velocity_z",
        changes: &[|t| {
            t.angular_velocity_x = 0.4;
            t.angular_velocity_z = -0.3;
        }],
    },
    Input {
        key: "tyre_slip_ratio",
        fields: "tire_slip_ratio_fl, _fr, _rl, _rr",
        changes: &[|t| {
            t.tire_slip_ratio_fl = 0.2;
            t.tire_slip_ratio_fr = 0.3;
            t.tire_slip_ratio_rl = 1.4;
            t.tire_slip_ratio_rr = 1.6;
        }],
    },
    Input {
        key: "wheel_speed",
        fields: "wheel_rotation_speed_fl, _fr, _rl, _rr",
        changes: &[|t| {
            t.wheel_rotation_speed_fl = 80.0;
            t.wheel_rotation_speed_fr = 81.0;
            t.wheel_rotation_speed_rl = 95.0;
            t.wheel_rotation_speed_rr = 96.0;
        }],
    },
    Input {
        key: "rumble_strip",
        fields: "wheel_on_rumble_strip_fl, _fr, _rl, _rr",
        changes: &[|t| {
            t.wheel_on_rumble_strip_fl = 1;
            t.wheel_on_rumble_strip_fr = 1;
            t.wheel_on_rumble_strip_rl = 1;
            t.wheel_on_rumble_strip_rr = 1;
        }],
    },
    Input {
        key: "puddle",
        fields: "wheel_in_puddle_fl, _fr, _rl, _rr",
        changes: &[|t| {
            t.wheel_in_puddle_fl = 1;
            t.wheel_in_puddle_fr = 1;
            t.wheel_in_puddle_rl = 1;
            t.wheel_in_puddle_rr = 1;
        }],
    },
    Input {
        key: "surface_rumble",
        fields: "surface_rumble_fl, _fr, _rl, _rr",
        changes: &[|t| {
            t.surface_rumble_fl = 0.6;
            t.surface_rumble_fr = 0.7;
            t.surface_rumble_rl = 0.8;
            t.surface_rumble_rr = 0.9;
        }],
    },
    Input {
        key: "tyre_combined_slip",
        fields: "tire_combined_slip_fl, _fr, _rl, _rr",
        changes: &[|t| {
            t.tire_combined_slip_fl = 0.5;
            t.tire_combined_slip_fr = 0.6;
            t.tire_combined_slip_rl = 1.5;
            t.tire_combined_slip_rr = 1.7;
        }],
    },
    Input {
        key: "car_class",
        fields: "car_class, car_performance_index",
        changes: &[|t| {
            t.car_class = 5;
            t.car_performance_index = 900;
        }],
    },
    Input {
        key: "cylinders",
        fields: "num_cylinders",
        changes: &[|t| t.num_cylinders = 8, |t| t.num_cylinders = 12],
    },
    Input {
        key: "car_group",
        fields: "car_group",
        changes: &[|t| t.car_group = 3],
    },
    Input {
        key: "smashable",
        fields: "smashable_vel_diff, smashable_mass",
        changes: &[|t| {
            t.smashable_vel_diff = 3.0;
            t.smashable_mass = 150.0;
        }],
    },
    Input {
        key: "torque",
        fields: "torque",
        changes: &[|t| t.torque = 650.0],
    },
    Input {
        key: "tyre_temp",
        fields: "tire_temp_fl, _fr, _rl, _rr",
        changes: &[|t| {
            t.tire_temp_fl = 180.0;
            t.tire_temp_fr = 182.0;
            t.tire_temp_rl = 195.0;
            t.tire_temp_rr = 197.0;
        }],
    },
    Input {
        key: "fuel",
        fields: "fuel",
        changes: &[|t| t.fuel = 0.4],
    },
    Input {
        key: "race_progress",
        fields: "distance_traveled, best_lap, last_lap, current_lap, current_race_time, lap_number, race_position",
        changes: &[|t| {
            t.distance_traveled = 12_000.0;
            t.best_lap = 91.5;
            t.last_lap = 92.25;
            t.current_lap = 30.0;
            t.current_race_time = 214.0;
            t.lap_number = 3;
            t.race_position = 2;
        }],
    },
    Input {
        key: "driving_line",
        fields: "normalized_driving_line, normalized_ai_brake_difference",
        changes: &[|t| {
            t.normalized_driving_line = -60;
            t.normalized_ai_brake_difference = 90;
        }],
    },
];

/// `t` with every field a review state leaves at zero set to a plausible reading, so a probe
/// moves each field away from a real value.
fn with_extras(mut t: FH6TelemetryData) -> FH6TelemetryData {
    t.timestamp_ms = 1_000;
    t.normalized_suspension_travel_fl = 0.5;
    t.normalized_suspension_travel_fr = 0.5;
    t.normalized_suspension_travel_rl = 0.5;
    t.normalized_suspension_travel_rr = 0.5;
    t.suspension_travel_meters_fl = 0.05;
    t.suspension_travel_meters_fr = 0.05;
    t.suspension_travel_meters_rl = 0.05;
    t.suspension_travel_meters_rr = 0.05;
    t.car_ordinal = 1_000;
    t
}

/// The mid-cruise review state with extras: the first scenario, and the "normal reading" the
/// robustness gate starts from.
fn base_packet() -> FH6TelemetryData {
    with_extras(STATES[1].telemetry())
}

/// A packet sequence a probe drives: the packet for update `i`, before the clock runs.
struct Scenario {
    name: &'static str,
    packet: fn(u32) -> FH6TelemetryData,
}

/// Update `i` of `scenario` as the game would send it: the timestamp counts up and the car moves
/// along its velocity.
fn packet_at(scenario: &Scenario, i: u32) -> FH6TelemetryData {
    let mut t = (scenario.packet)(i);
    let secs = i as f32 * SEQUENCE_DT;
    t.timestamp_ms = t.timestamp_ms.wrapping_add((secs * 1_000.0).round() as u32);
    t.position_x += t.velocity_x * secs;
    t.position_y += t.velocity_y * secs;
    t.position_z += t.velocity_z * secs;
    t
}

/// The scenarios every dash is probed in: the four review states, cruise first, and a lift off
/// from the limiter to cruise (so a peak or a falling reading differs from the live one).
const COMMON: &[Scenario] = &[
    Scenario {
        name: "cruise",
        packet: |_| base_packet(),
    },
    Scenario {
        name: "idle",
        packet: |_| with_extras(STATES[0].telemetry()),
    },
    Scenario {
        name: "redline",
        packet: |_| with_extras(STATES[2].telemetry()),
    },
    Scenario {
        name: "drift braking",
        packet: |_| with_extras(STATES[3].telemetry()),
    },
    Scenario {
        name: "lift off",
        packet: |i| {
            if i < LEAD / 2 {
                with_extras(STATES[2].telemetry())
            } else {
                base_packet()
            }
        },
    },
];

/// Scenarios for inputs a dash reads only in combination with others (a lamp that needs two
/// conditions). A dash adds its own here when its matrix row lists such an input; its probes
/// then run in [`COMMON`] and in these. The matrix's `## Scenarios` table lists them.
const DASH_SCENARIOS: &[(ClusterTheme, Scenario)] = &[
    // BoschDdu's race page: a lap under way, tyre temperatures, a draining tank, and wheelspin
    // under throttle at the rear only, so the TC column's drivetrain (as front drive its fronts
    // are under the column's first step) and each tyre's grip pip (combined slip, which the probe
    // lifts past 1.0 at the rear) are reachable.
    (
        ClusterTheme::BoschDdu,
        Scenario {
            name: "race lap, rear wheelspin",
            packet: |i| {
                let mut t = base_packet();
                let secs = i as f32 * SEQUENCE_DT;
                t.tire_temp_fl = 184.0;
                t.tire_temp_fr = 186.0;
                t.tire_temp_rl = 197.0;
                t.tire_temp_rr = 199.0;
                t.tire_slip_ratio_fl = 0.3;
                t.tire_slip_ratio_fr = 0.3;
                t.tire_slip_ratio_rl = 1.3;
                t.tire_slip_ratio_rr = 1.3;
                t.tire_combined_slip_fl = 0.4;
                t.tire_combined_slip_fr = 0.4;
                t.tire_combined_slip_rl = 0.6;
                t.tire_combined_slip_rr = 0.6;
                t.fuel = 0.62;
                t.lap_number = 2;
                t.race_position = 3;
                t.best_lap = 92.4;
                t.last_lap = 93.1;
                t.current_lap = 41.0 + secs;
                t.current_race_time = 226.5 + secs;
                t.distance_traveled = 7_350.0 + t.speed_ms * secs;
                t
            },
        },
    ),
    (
        ClusterTheme::TeslaAdas,
        Scenario {
            name: "wet race on the kerb",
            // A race lap off the game's line with a braking cue, the left wheels on a kerb and in a
            // puddle, and the rear tyres past the grip limit: every part the full Data Out list
            // drives is drawn, so the warm-frame gate measures those paths too.
            packet: |i| FH6TelemetryData {
                current_lap: 41.5 + i as f32 * SEQUENCE_DT,
                current_race_time: 214.0,
                best_lap: 91.5,
                last_lap: 92.25,
                lap_number: 2,
                race_position: 2,
                normalized_driving_line: 70,
                normalized_ai_brake_difference: 80,
                wheel_on_rumble_strip_fl: 1,
                wheel_on_rumble_strip_rl: 1,
                wheel_in_puddle_fl: 1,
                wheel_in_puddle_rl: i32::from(i % 2 == 0),
                tire_combined_slip_rl: 1.4,
                tire_combined_slip_rr: 1.8,
                ..base_packet()
            },
        },
    ),
    // ValkyrieLmp1's derived ABS lamp: braking harder than 30% while decelerating at 0.85 g or more.
    (
        ClusterTheme::ValkyrieLmp1,
        Scenario {
            name: "threshold braking, brake off",
            packet: |_| {
                let mut t = base_packet();
                t.acceleration_z = -0.95 * 9.806_65;
                t.accel = 0;
                t
            },
        },
    ),
    // Its derived TC lamp: throttle with the body slip growing faster than 8 deg/s, unless
    // front-wheel drive.
    (
        ClusterTheme::ValkyrieLmp1,
        Scenario {
            name: "power oversteer, front drive",
            packet: |i| {
                let mut t = base_packet();
                t.speed_ms = 25.0;
                t.accel = 230;
                t.drivetrain_type = 0;
                let (s, c) = (2.0 + 0.6 * i as f32).to_radians().sin_cos();
                t.velocity_x = t.speed_ms * s;
                t.velocity_z = t.speed_ms * c;
                t
            },
        },
    ),
    (
        ClusterTheme::ValkyrieLmp1,
        Scenario {
            name: "power on, rear drive, straight",
            packet: |_| {
                let mut t = base_packet();
                t.speed_ms = 25.0;
                t.accel = 230;
                t.drivetrain_type = 1;
                t.velocity_x = 0.0;
                t.velocity_z = t.speed_ms;
                t
            },
        },
    ),
    // BionicSpaceframe's lamps need two things at once: SPIN a slipping driven tyre and throttle,
    // LOCK a slipping front tyre and brake, and FUEL a low tank that has been seen to move (the
    // probe's 0.4 moves it, so the lamp lights once the value is back).
    (
        ClusterTheme::BionicSpaceframe,
        Scenario {
            name: "every tyre slipping, off the pedals, low tank",
            packet: |_| {
                let mut t = base_packet();
                t.accel = 0;
                t.brake = 0;
                t.tire_slip_ratio_fl = -1.3;
                t.tire_slip_ratio_fr = -1.3;
                t.tire_slip_ratio_rl = 1.3;
                t.tire_slip_ratio_rr = 1.3;
                t.fuel = 0.05;
                t
            },
        },
    ),
    // The base packet is front drive, and the slip probe spins only the rear tyres.
    (
        ClusterTheme::BionicSpaceframe,
        Scenario {
            name: "rear drive, on the throttle",
            packet: |_| {
                let mut t = base_packet();
                t.drivetrain_type = 1;
                t.accel = 230;
                t
            },
        },
    ),
    // AmgMbuxSupersport's torque model: under the idle with power on, the idle is the model's
    // floor of n (τ = P·60 / (2π·max(rpm, idle, 500))).
    (
        ClusterTheme::AmgMbuxSupersport,
        Scenario {
            name: "lugging under the idle, power on",
            packet: |_| {
                let mut t = base_packet();
                t.engine_idle_rpm = 1000.0;
                t.current_engine_rpm = 700.0;
                t.power_watts = 30_000.0;
                t
            },
        },
    ),
    // Gt7ModularTripod's SPIN lamp: throttle with a driven tyre past its grip. The common
    // scenarios are front drive, and the probe's front tyres stay under it.
    (
        ClusterTheme::Gt7ModularTripod,
        Scenario {
            name: "power on, rear drive, tyres near the limit",
            packet: |_| {
                let mut t = base_packet();
                t.accel = 230;
                t.drivetrain_type = 1;
                t.tire_slip_ratio_rl = 0.5;
                t.tire_slip_ratio_rr = 0.5;
                t
            },
        },
    ),
    // Its LOCK lamp turns the display to the BRAKE page: no input of its own, but the warm-frame
    // gate then runs that page, the slide between two pages and the brake bar's red share.
    (
        ClusterTheme::Gt7ModularTripod,
        Scenario {
            name: "front wheels lock on the brake",
            packet: |i| {
                let mut t = base_packet();
                let lock = if i < LEAD / 2 { -0.4 } else { -1.3 };
                t.accel = 0;
                t.brake = 230;
                t.acceleration_z = -0.95 * 9.806_65;
                t.tire_slip_ratio_fl = lock;
                t.tire_slip_ratio_fr = lock;
                t.tire_slip_ratio_rl = -0.3;
                t.tire_slip_ratio_rr = -0.3;
                t
            },
        },
    ),
    // SimPitWall learns the engine's power curve at full throttle and shows it once three rpm
    // bands are known: a pull in 3rd goes up through a dozen of them. The upshift then draws the
    // landing marker with the share of the power it finds, so the warm-frame gate runs those
    // paths too.
    (
        ClusterTheme::SimPitWall,
        Scenario {
            name: "full-throttle pull, upshift",
            packet: |i| {
                const SHIFT_AT: u32 = 26;
                // Engine rpm for each m/s in 3rd and in 4th.
                const RATIOS: [f32; 2] = [211.0, 159.0];
                let mut t = base_packet();
                let up = i >= SHIFT_AT;
                let third = 2_600.0 + 130.0 * i.min(SHIFT_AT) as f32;
                let fourth = third * RATIOS[1] / RATIOS[0] + 40.0 * i.saturating_sub(SHIFT_AT) as f32;
                t.gear = if up { 4 } else { 3 };
                t.current_engine_rpm = if up { fourth } else { third };
                t.speed_ms = t.current_engine_rpm / RATIOS[usize::from(up)];
                t.power_watts = 36.0 * t.current_engine_rpm;
                t.accel = 255;
                t
            },
        },
    ),
];

// --- Field coverage --------------------------------------------------------------------------

/// The field names in a matrix `fields` cell: `tire_slip_angle_fl, _fr` names
/// `tire_slip_angle_fl` and `tire_slip_angle_fr`.
fn expand(fields: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for part in fields.split(',').map(str::trim) {
        let name = match (part.strip_prefix('_'), out.last()) {
            (Some(suffix), Some(prev)) => match prev.rsplit_once('_') {
                Some((stem, _)) => format!("{stem}_{suffix}"),
                None => part.to_owned(),
            },
            _ => part.to_owned(),
        };
        out.push(name);
    }
    out
}

/// `t` as `serde_json` writes it: field name -> value.
fn json_fields(t: &FH6TelemetryData) -> Map<String, Value> {
    match serde_json::to_value(t).expect("serialise telemetry") {
        Value::Object(fields) => fields,
        other => panic!("telemetry serialises as an object, not {other}"),
    }
}

/// The fields whose values differ between `a` and `b`.
fn changed_fields(a: &FH6TelemetryData, b: &FH6TelemetryData) -> BTreeSet<String> {
    let (a, b) = (json_fields(a), json_fields(b));
    a.iter()
        .filter(|(k, v)| b.get(*k) != Some(*v))
        .map(|(k, _)| k.clone())
        .collect()
}

/// Each field of [`FH6TelemetryData`] belongs to exactly one input, and each probe value changes
/// exactly its input's fields, so a new field fails here until it has a column.
#[test]
fn every_telemetry_field_has_exactly_one_input() {
    let base = base_packet();
    let all: BTreeSet<String> = json_fields(&base).keys().cloned().collect();
    let mut covered = BTreeSet::new();
    let mut keys = BTreeSet::new();
    for input in INPUTS {
        assert!(keys.insert(input.key), "two inputs are called `{}`", input.key);
        let fields: BTreeSet<String> = expand(input.fields).into_iter().collect();
        for field in &fields {
            assert!(
                all.contains(field),
                "`{}` names {field}, which is not a telemetry field",
                input.key
            );
            assert!(covered.insert(field.clone()), "{field} is in two inputs");
        }
        assert!(!input.changes.is_empty(), "`{}` has no probe value", input.key);
        for (n, change) in input.changes.iter().enumerate() {
            let mut t = base.clone();
            change(&mut t);
            assert_eq!(
                changed_fields(&base, &t),
                fields,
                "probe value {n} of `{}` must change exactly its fields",
                input.key
            );
        }
    }
    let missing: Vec<_> = all.difference(&covered).collect();
    assert!(missing.is_empty(), "telemetry fields with no input: {missing:?}");
}

#[test]
fn field_lists_expand_suffixes() {
    assert_eq!(expand("gear"), ["gear"]);
    assert_eq!(expand("yaw, pitch, roll"), ["yaw", "pitch", "roll"]);
    assert_eq!(
        expand("tire_slip_angle_fl, _fr, _rl, _rr"),
        [
            "tire_slip_angle_fl",
            "tire_slip_angle_fr",
            "tire_slip_angle_rl",
            "tire_slip_angle_rr"
        ]
    );
}

// --- The no-op kit ---------------------------------------------------------------------------

fn block_on<F: Future>(f: F) -> F::Output {
    let mut f = pin!(f);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(v) = f.as_mut().poll(&mut cx) {
            return v;
        }
        std::thread::yield_now();
    }
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A kit on wgpu's no-op device: clusters build, update and record frames as on a GPU, and
/// `render` records (and discards) the passes, which is what generates missing glyphs.
struct NoopKit {
    device: wgpu::Device,
    queue: wgpu::Queue,
    kit: Kit,
    tokens: Tokens,
    target: Offscreen,
}

/// A probe's fingerprints, one per entry of [`CHECKS`], and the glyph atlas generation they were
/// recorded at (frames compare only at the same generation).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Timeline {
    prints: [u64; CHECKS.len()],
    generation: u32,
}

impl NoopKit {
    fn new(fonts: bool) -> Self {
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = wgpu::Backends::NOOP;
        desc.backend_options.noop.enable = true;
        let instance = wgpu::Instance::new(desc);
        let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
            .expect("wgpu no-op adapter (is the `noop` feature on?)");
        let (device, queue) =
            block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).expect("no-op device");
        let tokens = Tokens::load(&repo_root().join("data/design_tokens.json")).expect("tokens");
        let mut kit = Kit::new(&device, &queue, tokens.clone()).expect("kit");
        if fonts {
            kit.fonts_mut()
                .load_dir(&repo_root().join("assets/fonts"))
                .expect("fonts");
            kit.bind_font_roles();
        }
        let target = Offscreen::new(&device, TARGET.0, TARGET.1);
        Self {
            device,
            queue,
            kit,
            tokens,
            target,
        }
    }

    fn make(&mut self, entry: &ClusterEntry, assets: bool) -> Box<dyn Cluster> {
        let dir = repo_root().join("assets");
        let mut setup = self
            .kit
            .setup(&self.device, &self.queue, assets.then_some(dir.as_path()));
        (entry.make)(&mut setup)
    }

    /// Records `cluster`'s frame, rendering (on the no-op device) until every glyph it uses is
    /// in the atlas, so the scene holds the complete frame.
    fn draw_complete(&mut self, cluster: &dyn Cluster, layout: &Layout) {
        for _ in 0..64 {
            {
                let mut p = self.kit.begin_frame(layout);
                cluster.draw(&mut p, layout);
            }
            if self.kit.scene().missing_glyph_count() == 0 {
                return;
            }
            let mut encoder = self
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
            self.kit.render(
                &self.device,
                &self.queue,
                &mut encoder,
                self.target.view(),
                OFFSCREEN_FORMAT,
                TARGET,
                1.0,
            );
            self.queue.submit([encoder.finish()]);
            self.kit.frame_submitted();
        }
        panic!("glyphs still missing after 64 frames");
    }

    /// A fresh `entry` driven through `scenario` in `view`, with `change` applied to the packets
    /// of the hold window, fingerprinted after each update in [`CHECKS`]. Recorded again when the
    /// atlas grew on the way, so all four prints share one generation.
    fn timeline(
        &mut self,
        entry: &ClusterEntry,
        drive: &Drive,
        view: View,
        scenario: &Scenario,
        change: Option<Change>,
    ) -> Timeline {
        let frames = LEAD + HOLD + TAIL;
        for _ in 0..4 {
            let start = self.kit.fonts().atlas_generation();
            let mut cluster = self.make(entry, true);
            let layout = placement::layout(entry.theme, &drive.config, &self.tokens, view, TARGET);
            let ctx = drive.ctx(view);
            let mut driver = Driver::new();
            let mut prints = [0; CHECKS.len()];
            let mut next = 0;
            for i in 0..frames {
                let mut packet = packet_at(scenario, i);
                if let Some(change) = change.filter(|_| (LEAD..LEAD + HOLD).contains(&i)) {
                    change(&mut packet);
                }
                driver.step(cluster.as_mut(), &packet, &ctx, SEQUENCE_DT);
                if CHECKS.get(next) == Some(&i) {
                    self.draw_complete(cluster.as_ref(), &layout);
                    prints[next] = self.kit.scene().fingerprint();
                    next += 1;
                }
            }
            let generation = self.kit.fonts().atlas_generation();
            if generation == start {
                return Timeline { prints, generation };
            }
        }
        panic!("the glyph atlas grew on four runs of the same probe");
    }
}

/// What a driver passes besides telemetry, owned so it does not borrow the kit.
struct Drive {
    config: AppConfig,
    palette: Palette,
    tokens: Tokens,
    fonts: FontChoice,
    logo: Logo,
    limiter_style: LimiterStyle,
}

impl Drive {
    fn new(nk: &NoopKit, entry: &ClusterEntry) -> Self {
        Self {
            config: AppConfig::default(),
            palette: Palette::family(&nk.tokens, entry.family.key()),
            tokens: nk.tokens.clone(),
            fonts: nk.kit.font_choice(None),
            logo: Logo::default(),
            limiter_style: LimiterStyle::Strobe,
        }
    }

    /// Speed in km/h and power in kW, or the defaults (mph, hp), with the limiter in `style`.
    fn set_units_and_limiter(&mut self, kmh: bool, style: LimiterStyle) {
        self.config.speed_unit = if kmh { SpeedUnit::Kmh } else { SpeedUnit::Mph };
        self.config.power_unit = if kmh { PowerUnit::Kw } else { PowerUnit::Hp };
        self.config.limiter_style = style;
        self.limiter_style = style;
    }

    fn ctx(&self, view: View) -> DriveContext<'_> {
        DriveContext {
            config: &self.config,
            palette: &self.palette,
            tokens: &self.tokens,
            fonts: self.fonts,
            logo: &self.logo,
            view,
            limiter_style: self.limiter_style,
        }
    }
}

/// The views the catalog designs `entry` for (a raised HUD draws in the cockpit layout).
fn designed_views(entry: &ClusterEntry) -> Vec<View> {
    let Some(row) = catalog::entry(entry.theme) else {
        return vec![View::Cockpit];
    };
    let mut views = Vec::new();
    if row.views.cockpit || row.views.raised_hud {
        views.push(View::Cockpit);
    }
    if row.views.hood {
        views.push(View::Hood);
    }
    views
}

/// The layouts `entry` draws in `view`: the view's own, and in the cockpit the compact one of a
/// dash that has one (`fh6_clusters::binnacle`).
fn layouts(entry: &ClusterEntry, config: &AppConfig, tokens: &Tokens, view: View) -> Vec<Layout> {
    let own = placement::layout(entry.theme, config, tokens, view, TARGET);
    let has_compact = binnacle::row(entry.theme, config).is_some_and(|row| row.compact.is_some());
    let compact = (view == View::Cockpit && has_compact).then_some(Layout { compact: true, ..own });
    std::iter::once(own).chain(compact).collect()
}

fn panic_text(payload: &(dyn Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "a non-text panic".to_owned())
}

/// Runs `gate` for every registry dash on `threads` threads, each with its own no-op kit (with
/// or without the repo's fonts), and returns every failure in registry order. A panic fails
/// that dash, not the whole gate.
fn for_each_dash(
    fonts: bool,
    threads: usize,
    gate: impl Fn(&mut NoopKit, &ClusterEntry) -> Vec<String> + Sync,
) -> Vec<String> {
    let mut results: Vec<(usize, Vec<String>)> = std::thread::scope(|s| {
        let workers: Vec<_> = (0..threads)
            .map(|k| {
                let gate = &gate;
                s.spawn(move || {
                    let mut nk = NoopKit::new(fonts);
                    REGISTRY
                        .iter()
                        .enumerate()
                        .skip(k)
                        .step_by(threads)
                        .map(|(i, entry)| {
                            let failures =
                                catch_unwind(AssertUnwindSafe(|| gate(&mut nk, entry))).unwrap_or_else(|p| {
                                    vec![format!("{}: panicked: {}", entry.theme.name(), panic_text(&*p))]
                                });
                            (i, failures)
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|w| w.join().expect("a gate worker"))
            .collect()
    });
    results.sort_by_key(|(i, _)| *i);
    // A shared helper that breaks fails every dash at once: keep the report readable.
    for (i, failures) in &mut results {
        if failures.len() > MAX_REPORTED {
            let more = failures.len() - MAX_REPORTED;
            failures.truncate(MAX_REPORTED);
            failures.push(format!("{}: and {more} more", REGISTRY[*i].theme.name()));
        }
    }
    results.into_iter().flat_map(|(_, f)| f).collect()
}

// --- G2 and G3: the matrix -------------------------------------------------------------------

fn matrix_path() -> PathBuf {
    repo_root().join("docs/TELEMETRY_USAGE_MATRIX.md")
}

/// The rows of the Markdown tables in the matrix section headed `## {heading}`, as trimmed
/// cells, without each table's header and separator rows and outside fenced code. The file may
/// have CRLF line endings (a Windows checkout).
fn table(heading: &str) -> Vec<Vec<String>> {
    let text = std::fs::read_to_string(matrix_path())
        .expect("docs/TELEMETRY_USAGE_MATRIX.md")
        .replace("\r\n", "\n");
    let (mut found, mut inside, mut fenced, mut header) = (false, false, false, true);
    let mut rows = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        if let Some(title) = line.strip_prefix("## ") {
            inside = title.trim() == heading;
            found |= inside;
            header = true;
            continue;
        }
        if !inside {
            continue;
        }
        let Some(inner) = line.strip_prefix('|').and_then(|l| l.strip_suffix('|')) else {
            header = true; // anything between tables ends the table
            continue;
        };
        let cells: Vec<String> = inner.split('|').map(|c| c.trim().to_owned()).collect();
        if header {
            header = false;
            continue;
        }
        let separator = cells
            .iter()
            .all(|c| !c.is_empty() && c.chars().all(|ch| matches!(ch, '-' | ':' | ' ')));
        if !separator {
            rows.push(cells);
        }
    }
    assert!(found, "docs/TELEMETRY_USAGE_MATRIX.md has no `## {heading}` section");
    rows
}

fn unquote(cell: &str) -> String {
    cell.trim().trim_matches('`').to_owned()
}

/// A declared row: the dash's display name and the input keys it reads.
struct Row {
    name: String,
    reads: BTreeSet<String>,
}

/// The `## Dashes` table: theme name -> row.
fn declared_matrix() -> BTreeMap<String, Row> {
    let mut rows = BTreeMap::new();
    for cells in table("Dashes") {
        let [theme, name, reads] = &cells[..] else {
            panic!("a Dashes row needs 3 cells (theme, dash, reads): {cells:?}");
        };
        let reads: BTreeSet<String> = if reads == "none" {
            BTreeSet::new()
        } else {
            reads.split(',').map(unquote).collect()
        };
        let theme = unquote(theme);
        let row = Row {
            name: name.clone(),
            reads,
        };
        assert!(
            rows.insert(theme.clone(), row).is_none(),
            "{theme} has two rows in the matrix"
        );
    }
    rows
}

#[test]
fn g3_the_matrix_inputs_table_matches_the_test() {
    let doc: Vec<(String, String)> = table("Inputs")
        .into_iter()
        .map(|cells| {
            let [key, fields] = &cells[..] else {
                panic!("an Inputs row needs 2 cells (key, fields): {cells:?}");
            };
            (unquote(key), fields.clone())
        })
        .collect();
    let code: Vec<(String, String)> = INPUTS.iter().map(|i| (i.key.to_owned(), i.fields.to_owned())).collect();
    assert_eq!(
        doc, code,
        "docs/TELEMETRY_USAGE_MATRIX.md `## Inputs` and the test's INPUTS differ"
    );
}

#[test]
fn g3_the_matrix_scenarios_table_matches_the_test() {
    let doc: Vec<(String, String)> = table("Scenarios")
        .into_iter()
        .map(|cells| {
            let [dash, scenario, _reachable] = &cells[..] else {
                panic!("a Scenarios row needs 3 cells (dash, scenario, makes reachable): {cells:?}");
            };
            (dash.clone(), scenario.clone())
        })
        .collect();
    let code: Vec<(String, String)> = DASH_SCENARIOS
        .iter()
        .map(|(theme, s)| {
            let entry = REGISTRY.iter().find(|e| e.theme == *theme).expect("a registry dash");
            (entry.name.to_owned(), s.name.to_owned())
        })
        .collect();
    assert_eq!(
        doc, code,
        "docs/TELEMETRY_USAGE_MATRIX.md `## Scenarios` and the test's DASH_SCENARIOS differ"
    );
}

/// The inputs that change `entry`'s frame in any of its designed views and scenarios.
fn observed_inputs(nk: &mut NoopKit, entry: &ClusterEntry) -> Result<BTreeSet<String>, String> {
    let drive = Drive::new(nk, entry);
    let own = DASH_SCENARIOS
        .iter()
        .filter(|(theme, _)| *theme == entry.theme)
        .map(|(_, s)| s);
    let scenarios: Vec<&Scenario> = COMMON.iter().chain(own).collect();
    let mut reads = BTreeSet::new();
    for view in designed_views(entry) {
        for scenario in &scenarios {
            let mut control = nk.timeline(entry, &drive, view, scenario, None);
            // The same packets must give the same frames, or the probes below mean nothing.
            let again = nk.timeline(entry, &drive, view, scenario, None);
            if again.generation == control.generation && again.prints != control.prints {
                return Err(format!(
                    "{}, {view:?}, {}: two fresh builds fed the same packets drew different frames \
                     (wall clock or unseeded randomness?)",
                    entry.theme.name(),
                    scenario.name
                ));
            }
            for input in INPUTS {
                if reads.contains(input.key) {
                    continue;
                }
                for &change in input.changes {
                    let mut probed = nk.timeline(entry, &drive, view, scenario, Some(change));
                    // The atlas only grows, so this settles on one generation.
                    while probed.generation != control.generation {
                        if probed.generation > control.generation {
                            control = nk.timeline(entry, &drive, view, scenario, None);
                        } else {
                            probed = nk.timeline(entry, &drive, view, scenario, Some(change));
                        }
                    }
                    if probed.prints != control.prints {
                        reads.insert(input.key.to_owned());
                        break;
                    }
                }
            }
        }
    }
    Ok(reads)
}

/// `keys` in matrix order and in the matrix's format (`a`, `b`), or "none".
fn join(keys: &BTreeSet<String>) -> String {
    if keys.is_empty() {
        "none".to_owned()
    } else {
        INPUTS
            .iter()
            .filter(|i| keys.contains(i.key))
            .map(|i| format!("`{}`", i.key))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

#[test]
fn g2_g3_dashes_read_exactly_the_inputs_the_matrix_declares() {
    let declared = declared_matrix();
    let known: BTreeSet<&str> = INPUTS.iter().map(|i| i.key).collect();
    let mut failures = Vec::new();
    for (theme, row) in &declared {
        if !REGISTRY.iter().any(|e| e.theme.name() == theme) {
            failures.push(format!("{theme}: matrix row for a dash not in the registry"));
        }
        for k in row.reads.iter().filter(|k| !known.contains(k.as_str())) {
            failures.push(format!("{theme}: unknown input `{k}`"));
        }
    }
    failures.extend(for_each_dash(true, 3, |nk, entry| {
        let theme = entry.theme.name();
        let Some(row) = declared.get(theme) else {
            return vec![format!("{theme}: no row in docs/TELEMETRY_USAGE_MATRIX.md")];
        };
        let mut failures = Vec::new();
        if row.name != entry.name {
            failures.push(format!(
                "{theme}: the matrix calls it {}, the registry {}",
                row.name, entry.name
            ));
        }
        match observed_inputs(nk, entry) {
            Err(e) => failures.push(e),
            Ok(seen) if seen != row.reads => {
                let mut why = Vec::new();
                let unkept: BTreeSet<_> = row.reads.difference(&seen).cloned().collect();
                if !unkept.is_empty() {
                    why.push(format!("listed but never change the frame: {}", join(&unkept)));
                }
                let unlisted: BTreeSet<_> = seen.difference(&row.reads).cloned().collect();
                if !unlisted.is_empty() {
                    why.push(format!("change the frame but are not listed: {}", join(&unlisted)));
                }
                failures.push(format!(
                    "{theme}: {}. Observed row: | `{theme}` | {} | {} |",
                    why.join("; "),
                    entry.name,
                    join(&seen)
                ));
            }
            Ok(_) => {}
        }
        failures
    }));
    assert!(failures.is_empty(), "G2/G3 failures:\n{}", failures.join("\n"));
}

// --- G5: hostile telemetry and odd targets ---------------------------------------------------

/// Seeded xorshift bytes.
fn noise(seed: u64) -> Vec<u8> {
    let mut x = 0x9E37_79B9_7F4A_7C15 ^ seed.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    (0..PACKET_LEN)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            (x >> 56) as u8
        })
        .collect()
}

/// Whole hostile packets, each as sent and with `IsRaceOn` forced to 1 (most fill patterns read
/// as racing off, and a dash may draw little then): every float word NaN, an infinity, the
/// largest or a subnormal float; every byte 0x00, 0xFF, 0x7F or 0x80; and seeded noise.
/// Production telemetry only reaches a dash through `decode`.
fn whole_packets() -> Vec<(String, FH6TelemetryData)> {
    let mut raw: Vec<(String, Vec<u8>)> = Vec::new();
    for (name, word) in [
        ("NaN", f32::NAN),
        ("+Inf", f32::INFINITY),
        ("-Inf", f32::NEG_INFINITY),
        ("f32::MAX", f32::MAX),
        ("-f32::MAX", f32::MIN),
        ("subnormal", f32::from_bits(1)),
    ] {
        let bytes = word.to_le_bytes().iter().copied().cycle().take(PACKET_LEN).collect();
        raw.push((format!("every word {name}"), bytes));
    }
    for byte in [0x00, 0xFF, 0x7F, 0x80] {
        raw.push((format!("every byte 0x{byte:02X}"), vec![byte; PACKET_LEN]));
    }
    for seed in 0..8 {
        raw.push((format!("noise {seed}"), noise(seed)));
    }
    let mut out: Vec<(String, FH6TelemetryData)> = Vec::new();
    for (name, mut bytes) in raw {
        out.push((name.clone(), decode(&bytes).expect("packet length")));
        bytes[0..4].copy_from_slice(&1i32.to_le_bytes());
        let racing = decode(&bytes).expect("packet length");
        if out.last().map(|(_, t)| t) != Some(&racing) {
            out.push((format!("{name}, racing"), racing));
        }
    }
    out
}

/// Packets that differ from the base packet in one place: each 4-byte word in turn (every float,
/// integer and byte field) set to the largest float, its negative, zero or the smallest
/// subnormal; integer extremes; and inconsistent readings a corrupt or modded car can send.
fn field_packets() -> Vec<(String, FH6TelemetryData)> {
    let base = base_packet();
    let base_bytes = encode(&base);
    let mut out: Vec<(String, FH6TelemetryData)> = Vec::new();
    let mut add = |name: String, t: FH6TelemetryData| {
        if t != base && !out.iter().any(|(_, o)| *o == t) {
            out.push((name, t));
        }
    };
    for off in (0..PACKET_LEN).step_by(4) {
        for (label, v) in [
            ("f32::MAX", f32::MAX),
            ("-f32::MAX", f32::MIN),
            ("0", 0.0),
            ("a subnormal", f32::from_bits(1)),
        ] {
            let mut bytes = base_bytes;
            bytes[off..off + 4].copy_from_slice(&v.to_le_bytes());
            let t = decode(&bytes).expect("packet length");
            let fields: Vec<String> = changed_fields(&base, &t).into_iter().collect();
            add(format!("{} from {label}", fields.join(", ")), t);
        }
    }
    let edits: [(&str, Change); 22] = [
        ("gear 255", |t| t.gear = 255),
        ("gear 12", |t| t.gear = 12),
        ("gear 10", |t| t.gear = 10),
        ("car_ordinal i32::MIN", |t| t.car_ordinal = i32::MIN),
        ("car_ordinal i32::MAX", |t| t.car_ordinal = i32::MAX),
        ("car_ordinal -1", |t| t.car_ordinal = -1),
        ("drivetrain -1", |t| t.drivetrain_type = -1),
        ("drivetrain 3", |t| t.drivetrain_type = 3),
        ("drivetrain i32::MAX", |t| t.drivetrain_type = i32::MAX),
        ("steer -128", |t| t.steer = -128),
        ("steer 127", |t| t.steer = 127),
        ("is_race_on -1", |t| t.is_race_on = -1),
        ("is_race_on 2", |t| t.is_race_on = 2),
        ("timestamp u32::MAX", |t| t.timestamp_ms = u32::MAX),
        ("every pedal 255", |t| {
            t.accel = 255;
            t.brake = 255;
            t.clutch = 255;
            t.hand_brake = 255;
        }),
        ("max_rpm and idle_rpm 0", |t| {
            t.engine_max_rpm = 0.0;
            t.engine_idle_rpm = 0.0;
        }),
        ("idle_rpm above max_rpm", |t| {
            t.engine_idle_rpm = 9_000.0;
            t.engine_max_rpm = 7_000.0;
        }),
        ("idle_rpm equal to max_rpm", |t| {
            t.engine_idle_rpm = 7_000.0;
            t.engine_max_rpm = 7_000.0;
        }),
        ("rpm far above max_rpm", |t| {
            t.current_engine_rpm = 3.0 * t.engine_max_rpm + 1_000.0
        }),
        ("max_rpm at the bound", |t| t.engine_max_rpm = MAX_ABS),
        ("speed negative", |t| t.speed_ms = -30.0),
        ("speed at the bound, velocity 0", |t| {
            t.speed_ms = MAX_ABS;
            t.velocity_x = 0.0;
            t.velocity_y = 0.0;
            t.velocity_z = 0.0;
        }),
    ];
    for (name, edit) in edits {
        let mut t = base_packet();
        edit(&mut t);
        add(name.to_owned(), t);
    }
    out
}

#[test]
fn the_robustness_packets_cover_every_field() {
    let base = base_packet();
    let mut touched = BTreeSet::new();
    for (_, t) in field_packets() {
        touched.extend(changed_fields(&base, &t));
    }
    let all: BTreeSet<String> = json_fields(&base).keys().cloned().collect();
    assert_eq!(touched, all, "a field the per-field sweep never sets");
    let whole = whole_packets();
    assert!(
        whole.iter().any(|(_, t)| t.is_race_on == 0),
        "a whole packet with racing off"
    );
    assert!(
        whole.iter().filter(|(_, t)| t.is_race_on == 1).count() >= 18,
        "racing variants"
    );
}

/// What a finished frame must hold: finite values, nothing dropped and no repairs since `since`.
fn check_frame(nk: &NoopKit, what: &str, since: u64, failures: &mut Vec<String>) {
    let scene = nk.kit.scene();
    let bad = scene.non_finite_count();
    if bad > 0 {
        failures.push(format!("{what}: {bad} NaN or infinite values in the frame"));
    }
    if scene.dropped() > 0 {
        failures.push(format!("{what}: {} items dropped (capacity reached)", scene.dropped()));
    }
    let repaired = repairs().wrapping_sub(since);
    if repaired > 0 {
        failures.push(format!(
            "{what}: the kit repaired {repaired} NaN or infinite values the dash computed"
        ));
    }
}

/// The G5 cases for one dash. `stage` names the case running, for a panic's message.
fn robustness(
    nk: &mut NoopKit,
    entry: &ClusterEntry,
    whole: &[(String, FH6TelemetryData)],
    fields: &[(String, FH6TelemetryData)],
    stage: &RefCell<String>,
    failures: &mut Vec<String>,
) {
    let theme = entry.theme.name();
    let mut drive = Drive::new(nk, entry);
    // Whole packets from a cold start, then after a normal reading at odd frame times, in every
    // view, with km/h and kW, and in each limiter style (the breath, which is reduced flash, and
    // steady, which a dash that has not adopted it shows as the breath).
    for (variant, view, kmh, style) in [
        ("cockpit", View::Cockpit, false, LimiterStyle::Strobe),
        ("cockpit, km/h, kW, breath", View::Cockpit, true, LimiterStyle::Breath),
        ("cockpit, steady limiter", View::Cockpit, false, LimiterStyle::Steady),
        ("hood", View::Hood, false, LimiterStyle::Strobe),
        ("chase", View::Chase, false, LimiterStyle::Strobe),
    ] {
        drive.set_units_and_limiter(kmh, style);
        let layouts = layouts(entry, &drive.config, &nk.tokens, view);
        for (name, packet) in whole {
            let what = format!("{theme}, {name}, {variant}");
            stage.replace(what.clone());
            let since = repairs();
            let mut cluster = nk.make(entry, true);
            let ctx = drive.ctx(view);
            let mut driver = Driver::new();
            for _ in 0..COLD_FRAMES {
                driver.step(cluster.as_mut(), packet, &ctx, SEQUENCE_DT);
            }
            std::hint::black_box(cluster.animating());
            for layout in &layouts {
                nk.draw_complete(cluster.as_ref(), layout);
                check_frame(nk, &format!("{what}, cold"), since, failures);
            }
            let since = repairs();
            driver.step(cluster.as_mut(), &base_packet(), &ctx, SEQUENCE_DT);
            // A zero dt is two packets in one frame; 5 s is a hitch.
            for dt in [SEQUENCE_DT, 0.0, 0.1, 0.25, 5.0] {
                driver.step(cluster.as_mut(), packet, &ctx, dt);
            }
            std::hint::black_box(cluster.animating());
            for layout in &layouts {
                nk.draw_complete(cluster.as_ref(), layout);
                check_frame(nk, &format!("{what}, after a reading"), since, failures);
            }
        }
    }
    drive.set_units_and_limiter(false, LimiterStyle::Strobe);
    // One field at a time on a warm dash, in each view it is designed for.
    for view in designed_views(entry) {
        let layouts = layouts(entry, &drive.config, &nk.tokens, view);
        let ctx = drive.ctx(view);
        let mut cluster = nk.make(entry, true);
        let mut driver = Driver::new();
        for _ in 0..COLD_FRAMES {
            driver.step(cluster.as_mut(), &base_packet(), &ctx, SEQUENCE_DT);
        }
        for (name, packet) in fields {
            let what = format!("{theme}, {view:?}, {name}");
            stage.replace(what.clone());
            let since = repairs();
            driver.step(cluster.as_mut(), packet, &ctx, SEQUENCE_DT);
            driver.step(cluster.as_mut(), packet, &ctx, 0.0);
            std::hint::black_box(cluster.animating());
            for layout in &layouts {
                nk.draw_complete(cluster.as_ref(), layout);
                check_frame(nk, &what, since, failures);
            }
            driver.step(cluster.as_mut(), &base_packet(), &ctx, SEQUENCE_DT);
        }
    }
    // Tiny, empty and very thin targets in every view.
    for view in [View::Cockpit, View::Hood, View::Chase] {
        for size in [(0, 0), (1, 1), (64, 36), (3840, 1), (1, 2160)] {
            let what = format!("{theme}, {view:?} at {}x{}", size.0, size.1);
            stage.replace(what.clone());
            let since = repairs();
            let mut cluster = nk.make(entry, true);
            let layout = placement::layout(entry.theme, &drive.config, &nk.tokens, view, size);
            {
                let ctx = drive.ctx(view);
                Driver::new().settle(cluster.as_mut(), &STATES[2], &ctx, COLD_FRAMES, SEQUENCE_DT);
            }
            nk.draw_complete(cluster.as_ref(), &layout);
            check_frame(nk, &what, since, failures);
        }
    }
}

#[test]
fn g5_hostile_telemetry_and_odd_targets_stay_finite() {
    let whole = whole_packets();
    let fields = field_packets();
    let failures = for_each_dash(true, 2, |nk, entry| {
        let stage = RefCell::new(String::from("setup"));
        let mut failures = Vec::new();
        let run = catch_unwind(AssertUnwindSafe(|| {
            robustness(nk, entry, &whole, &fields, &stage, &mut failures);
        }));
        if let Err(p) = run {
            failures.push(format!("{}: panicked: {}", stage.borrow(), panic_text(&*p)));
        }
        failures
    });
    assert!(failures.is_empty(), "G5 failures:\n{}", failures.join("\n"));
}

// --- The steady limiter style ---------------------------------------------------------------

/// Updates on the limiter before the steady gate looks: the springs, the gear's entry, the limiter
/// cue's ramp and the gear's 0.5 s pulse delay are all over. A dash that shows a longer past gets
/// as many as it takes until the hold is all of that past.
const STEADY_LEAD: u32 = 600;
/// Frames the steady gate compares: one second, two whole periods of the 2 Hz breath.
const STEADY_FRAMES: u32 = 40;
/// The steady gate's time step: the G ball's trail step (`common::gball`, one dot every 25 ms).
/// The trail's dots age between two samples, also when they all lie still under the opaque ball
/// (TeslaAdas), and at 60 Hz that hidden ageing repeats every three frames. At this step every
/// frame lands on a sample, so the trail holds still. The 10 Hz strobe still gets four frames a
/// period and the 2 Hz breath twenty.
const STEADY_DT: f32 = 0.025;
/// Dashes that have not adopted `FrameInput::limiter_style`, so Steady shows as the 2 Hz breath.
/// RetroCyber's change is in its rework; the gate fails once it is adopted, so the name goes.
const STEADY_NOT_ADOPTED: [ClusterTheme; 1] = [ClusterTheme::RetroCyber];
/// Dashes with a texture that flows with the engine, also at a standstill (LiquidGlass's light
/// under the rod). The gate builds them without assets, so that texture is not drawn and every
/// light still is.
const STEADY_WITHOUT_ASSETS: [ClusterTheme; 1] = [ClusterTheme::LiquidGlass];

/// What `read` makes of each of `frames` drawn frames of `entry` held on the limiter at a
/// standstill in `style`, [`STEADY_DT`] apart, after [`STEADY_LEAD`] updates and one of `offset`
/// seconds. Measured again when the glyph atlas grew on the way.
fn on_the_limiter<T>(
    nk: &mut NoopKit,
    entry: &ClusterEntry,
    view: View,
    style: LimiterStyle,
    offset: Option<f32>,
    frames: u32,
    read: impl Fn(&Scene) -> T,
) -> Vec<T> {
    // Standing still: the surfaces that travel with the car's speed do not move.
    let packet = FH6TelemetryData {
        is_race_on: 1,
        engine_max_rpm: 8_700.0,
        engine_idle_rpm: 900.0,
        current_engine_rpm: 8_680.0,
        gear: 4,
        accel: 255,
        ..FH6TelemetryData::default()
    };
    let mut drive = Drive::new(nk, entry);
    drive.set_units_and_limiter(false, style);
    let layout = placement::layout(entry.theme, &drive.config, &nk.tokens, view, TARGET);
    for _ in 0..4 {
        let start = nk.kit.fonts().atlas_generation();
        let mut cluster = nk.make(entry, !STEADY_WITHOUT_ASSETS.contains(&entry.theme));
        let ctx = drive.ctx(view);
        let mut driver = Driver::new();
        let past = cluster.history().map_or(0.0, |h| h.seconds + 1.0);
        for _ in 0..STEADY_LEAD.max((past / STEADY_DT) as u32) {
            driver.step(cluster.as_mut(), &packet, &ctx, STEADY_DT);
        }
        if let Some(offset) = offset {
            driver.step(cluster.as_mut(), &packet, &ctx, offset);
        }
        let mut seen = Vec::new();
        for _ in 0..frames {
            driver.step(cluster.as_mut(), &packet, &ctx, STEADY_DT);
            nk.draw_complete(cluster.as_ref(), &layout);
            seen.push(read(nk.kit.scene()));
        }
        if nk.kit.fonts().atlas_generation() == start {
            return seen;
        }
    }
    panic!("the glyph atlas grew on four runs of the same hold");
}

/// The frames (of [`STEADY_FRAMES`]) that differ from the first, for `entry` held on the limiter
/// at a standstill in `style`.
fn limiter_changes(nk: &mut NoopKit, entry: &ClusterEntry, view: View, style: LimiterStyle) -> Vec<u32> {
    let prints = on_the_limiter(nk, entry, view, style, None, STEADY_FRAMES, Scene::fingerprint);
    (0..)
        .zip(&prints)
        .filter(|(_, print)| Some(*print) != prints.first())
        .map(|(i, _)| i)
        .collect()
}

/// Every registry dash, so one that merges later is covered too. The recorder cannot tell a light
/// that flashes from a surface that moves with time, so the gate allows neither: with constant
/// telemetry at a standstill nothing in the frame may change. It does not see what only moves or
/// flashes while the car is moving, or an animation inside a shader; the flash audit of the held
/// sequence covers those. The same hold in Strobe must change, so the gate is known to see change
/// in that dash.
#[test]
fn the_steady_limiter_style_never_flashes_in_any_dash() {
    let failures = for_each_dash(true, 2, |nk, entry| {
        let theme = entry.theme;
        let mut failures = Vec::new();
        for view in designed_views(entry) {
            let steady = limiter_changes(nk, entry, view, LimiterStyle::Steady);
            if STEADY_NOT_ADOPTED.contains(&theme) {
                if steady.is_empty() {
                    failures.push(format!(
                        "{theme}, {view:?}: steady now, so take it out of STEADY_NOT_ADOPTED"
                    ));
                }
            } else if !steady.is_empty() {
                failures.push(format!(
                    "{theme}, {view:?}: {} of {STEADY_FRAMES} frames change on the limiter in Steady (first {:?})",
                    steady.len(),
                    &steady[..steady.len().min(6)]
                ));
            }
            if limiter_changes(nk, entry, view, LimiterStyle::Strobe).is_empty() {
                failures.push(format!(
                    "{theme}, {view:?}: nothing changes in Strobe, so this gate would miss a flash"
                ));
            }
        }
        failures
    });
    assert!(failures.is_empty(), "steady limiter failures:\n{}", failures.join("\n"));
}

/// Frames of one cycle of the 10 Hz strobe at [`STEADY_DT`], and the cycles the strobe check
/// compares: half a second, one whole swell of the 2 Hz breath.
const STROBE_FRAMES: usize = 4;
const STROBE_CYCLES: usize = 5;

/// Whether a light on `entry`, held on the limiter in Strobe, goes on and off ten times a second:
/// some piece is drawn at one point of every cycle and never at another point. What only swells
/// at 2 Hz, and what moves by itself (sparks), is not the same at one point of every cycle.
fn strobes(nk: &mut NoopKit, entry: &ClusterEntry, view: View) -> bool {
    // Half a step in, so no frame falls on an edge of the strobe.
    let frames = on_the_limiter(
        nk,
        entry,
        view,
        LimiterStyle::Strobe,
        Some(0.5 * STEADY_DT),
        (STROBE_CYCLES * STROBE_FRAMES) as u32,
        |scene| scene.piece_prints().into_iter().collect::<BTreeSet<u64>>(),
    );
    let at = |point: usize| frames.iter().skip(point).step_by(STROBE_FRAMES);
    (0..STROBE_FRAMES).any(|on| {
        let always = at(on).skip(1).fold(frames[on].clone(), |all, frame| &all & frame);
        (0..STROBE_FRAMES).any(|off| always.iter().any(|piece| at(off).all(|frame| !frame.contains(piece))))
    })
}

/// What a [`Lamp`] does on the limiter.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Show {
    /// The 10 Hz strobe, its dark half at a low level, as on most dashes.
    Flashes,
    /// The 2 Hz breath.
    Swells,
    /// Always lit and never twice in the same place, like a spark.
    Drifts,
}

/// A dash of one lamp, for the check of the strobe check.
struct Lamp {
    show: Show,
    t: f32,
}

impl Cluster for Lamp {
    fn update(&mut self, input: &FrameInput<'_>) {
        self.t = if input.signals.on_limiter {
            self.t + input.dt
        } else {
            0.0
        };
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let (x, light) = match self.show {
            Show::Flashes if Strobe::LIMITER.on(self.t) => (0.0, 1.0),
            Show::Flashes => (0.0, 0.3),
            Show::Swells => (0.0, Strobe::breath(self.t)),
            Show::Drifts => (self.t, 1.0),
        };
        p.fill(&Shape::circle(vec2(x, 0.0), 10.0), Color::WHITE.with_alpha(light));
    }
}

#[test]
fn the_strobe_check_sees_a_flash_and_neither_a_swell_nor_a_spark() {
    type Make = fn(&mut Setup<'_>) -> Box<dyn Cluster>;
    fn lamp(show: Show) -> Box<dyn Cluster> {
        Box::new(Lamp { show, t: 0.0 })
    }
    let mut nk = NoopKit::new(false);
    let lamps: [(Show, Make); 3] = [
        (Show::Flashes, |_| lamp(Show::Flashes)),
        (Show::Swells, |_| lamp(Show::Swells)),
        (Show::Drifts, |_| lamp(Show::Drifts)),
    ];
    for (show, make) in lamps {
        let entry = ClusterEntry { make, ..REGISTRY[0] };
        assert_eq!(
            strobes(&mut nk, &entry, View::Cockpit),
            show == Show::Flashes,
            "{show:?}"
        );
    }
}

/// The help line of the OSD's Limiter light row is read from the dash's catalogue row
/// (`CatalogEntry::limiter_light`), so all it can say has to be true: with a limiter light, that
/// it flashes ten times a second in Strobe and swells in Breath; without one, that nothing on the
/// dash does either. A dash that does only one of the two fails here, whatever its row says: the
/// line has no words for it.
#[test]
fn every_dash_says_in_the_catalogue_whether_it_has_a_limiter_light() {
    let failures = for_each_dash(true, 2, |nk, entry| {
        let theme = entry.theme;
        let says = catalog::entry(theme).is_some_and(|row| row.limiter_light);
        let mut failures = Vec::new();
        for view in designed_views(entry) {
            let flashes = strobes(nk, entry, view);
            let swells = !limiter_changes(nk, entry, view, LimiterStyle::Breath).is_empty();
            if (flashes, swells) != (says, says) {
                failures.push(format!(
                    "{theme}, {view:?}: its catalogue row says limiter_light: {says}. On its limiter, a light flashes at 10 Hz in Strobe: {flashes}; something changes in Breath: {swells}"
                ));
            }
        }
        failures
    });
    assert!(failures.is_empty(), "limiter light failures:\n{}", failures.join("\n"));
}

// --- Face light ------------------------------------------------------------------------------

/// Updates on a review state before the Face light gate looks.
const FACE_LEAD: u32 = 60;

/// `entry`'s frames at idle and at cruise in each Face light, in the order of
/// [`FaceLight::ALL`]. Recorded again when the glyph atlas grew on the way.
fn face_light_frames(nk: &mut NoopKit, entry: &ClusterEntry, view: View) -> [[u64; 2]; 3] {
    let mut drive = Drive::new(nk, entry);
    for _ in 0..4 {
        let start = nk.kit.fonts().atlas_generation();
        let mut prints = [[0; 2]; 3];
        for (light, print) in FaceLight::ALL.into_iter().zip(&mut prints) {
            drive.config.face_light = light;
            let layout = placement::layout(entry.theme, &drive.config, &nk.tokens, view, TARGET);
            let mut cluster = nk.make(entry, true);
            let ctx = drive.ctx(view);
            let mut driver = Driver::new();
            for (state, slot) in STATES.iter().zip(print) {
                driver.settle(cluster.as_mut(), state, &ctx, FACE_LEAD, SEQUENCE_DT);
                nk.draw_complete(cluster.as_ref(), &layout);
                *slot = nk.kit.scene().fingerprint();
            }
        }
        if nk.kit.fonts().atlas_generation() == start {
            return prints;
        }
    }
    panic!("the glyph atlas grew on four runs of the same states");
}

/// The Face light is for the dashes with a still part over the house level
/// (`common::face_light::supported`), and for no other: every other dash draws the same frame in
/// all three choices, and a listed one that has shipped draws three different ones, so it cannot
/// merge on the recreation terms without the way down they ask for. What each choice shows is the
/// dash's own test: its live light must not change with it.
#[test]
fn the_face_light_changes_the_listed_dashes_and_no_other() {
    let failures = for_each_dash(true, 2, |nk, entry| {
        let theme = entry.theme;
        let mut failures = Vec::new();
        for view in designed_views(entry) {
            let [real, dim, dark] = face_light_frames(nk, entry, view);
            if !face_light::supported(theme) {
                if dim != real || dark != real {
                    failures.push(format!(
                        "{theme}, {view:?}: the frame changes with the Face light, so list it in face_light::supported"
                    ));
                }
            } else if catalog::is_shipped(theme) && (dim == real || dark == real || dim == dark) {
                failures.push(format!(
                    "{theme}, {view:?}: two Face light choices draw the same frame; it must read face_light::chosen"
                ));
            }
        }
        failures
    });
    assert!(failures.is_empty(), "Face light failures:\n{}", failures.join("\n"));
}

// --- Warm frames allocate nothing ------------------------------------------------------------

#[test]
fn warm_frames_do_not_allocate() {
    let failures = for_each_dash(true, 1, |nk, entry| {
        let mut failures = Vec::new();
        let drive = Drive::new(nk, entry);
        let own = DASH_SCENARIOS
            .iter()
            .filter(|(theme, _)| *theme == entry.theme)
            .flat_map(|(_, s)| (0..4).map(move |i| packet_at(s, i)));
        let frames: Vec<FH6TelemetryData> = (0..SEQUENCE_FRAMES)
            .map(sequence_frame)
            .chain(STATES.iter().map(|s| with_extras(s.telemetry())))
            .chain(own)
            .collect();
        // Pass 2 reads slightly different values, so a cache keyed by value would miss.
        let perturbed: Vec<FH6TelemetryData> = frames
            .iter()
            .map(|t| FH6TelemetryData {
                current_engine_rpm: t.current_engine_rpm + 7.0,
                speed_ms: t.speed_ms * 1.003,
                ..t.clone()
            })
            .collect();
        for view in designed_views(entry) {
            let mut cluster = nk.make(entry, true);
            let layouts = layouts(entry, &drive.config, &nk.tokens, view);
            let ctx = drive.ctx(view);
            let mut driver = Driver::new();
            // Pass 1 warms caches and the glyph atlas on every frame.
            for packet in &frames {
                driver.step(cluster.as_mut(), packet, &ctx, SEQUENCE_DT);
                for layout in &layouts {
                    nk.draw_complete(cluster.as_ref(), layout);
                }
            }
            // Pass 2 is measured.
            let mut worst = (0, 0);
            for (i, packet) in perturbed.iter().enumerate() {
                let info = allocation_counter::measure(|| {
                    driver.step(cluster.as_mut(), packet, &ctx, SEQUENCE_DT);
                    std::hint::black_box(cluster.animating());
                    for layout in &layouts {
                        let mut p = nk.kit.begin_frame(layout);
                        cluster.draw(&mut p, layout);
                    }
                });
                if info.count_total > worst.1 {
                    worst = (i, info.count_total);
                }
            }
            if worst.1 > 0 {
                failures.push(format!(
                    "{}, {view:?}: {} heap allocations in warm frame {} of the review sequence",
                    entry.theme.name(),
                    worst.1,
                    worst.0
                ));
            }
        }
        failures
    });
    assert!(failures.is_empty(), "allocating dashes:\n{}", failures.join("\n"));
}

/// The allocation gate is only as good as the counter: it must see an allocation on this thread.
#[test]
fn the_allocation_counter_sees_allocations() {
    let info = allocation_counter::measure(|| {
        std::hint::black_box(vec![0u8; 64]);
    });
    assert!(info.count_total >= 1, "allocation-counter is not the global allocator");
}

// --- No asset folder -------------------------------------------------------------------------

#[test]
fn dashes_build_and_draw_without_assets() {
    let whole = whole_packets();
    let failures = for_each_dash(false, 1, |nk, entry| {
        let theme = entry.theme.name();
        let mut failures = Vec::new();
        let drive = Drive::new(nk, entry);
        let layout = placement::layout(entry.theme, &drive.config, &nk.tokens, View::Cockpit, TARGET);
        let ctx = drive.ctx(View::Cockpit);
        for state in &STATES {
            let since = repairs();
            let mut cluster = nk.make(entry, false);
            Driver::new().settle(cluster.as_mut(), state, &ctx, COLD_FRAMES, SEQUENCE_DT);
            nk.draw_complete(cluster.as_ref(), &layout);
            let what = format!("{theme} without assets, {}", state.name);
            check_frame(nk, &what, since, &mut failures);
            if nk.kit.scene().instance_count() == 0 {
                failures.push(format!("{what}: draws nothing"));
            }
        }
        for (name, packet) in &whole {
            let since = repairs();
            let mut cluster = nk.make(entry, false);
            let mut driver = Driver::new();
            for _ in 0..COLD_FRAMES {
                driver.step(cluster.as_mut(), packet, &ctx, SEQUENCE_DT);
            }
            nk.draw_complete(cluster.as_ref(), &layout);
            check_frame(nk, &format!("{theme} without assets, {name}"), since, &mut failures);
        }
        failures
    });
    assert!(failures.is_empty(), "no-asset failures:\n{}", failures.join("\n"));
}

// --- Compact layouts -------------------------------------------------------------------------

/// A dash whose row in the binnacle table has a compact layout draws it: its frame is another one
/// than the full layout's. Every other gate would pass a dash that ignores `Layout::compact`.
#[test]
fn a_dash_with_a_compact_layout_draws_it() {
    let failures = for_each_dash(true, 2, |nk, entry| {
        let theme = entry.theme.name();
        let drive = Drive::new(nk, entry);
        let layouts = layouts(entry, &drive.config, &nk.tokens, View::Cockpit);
        let [own, compact] = layouts.as_slice() else {
            return Vec::new();
        };
        let mut cluster = nk.make(entry, true);
        let ctx = drive.ctx(View::Cockpit);
        Driver::new().settle(cluster.as_mut(), &STATES[1], &ctx, COLD_FRAMES, SEQUENCE_DT);
        let mut print = |layout: &Layout| {
            nk.draw_complete(cluster.as_ref(), layout);
            nk.kit.scene().fingerprint()
        };
        // The first pass fills the glyph atlas: prints compare only at one generation of it.
        print(own);
        print(compact);
        let (full, small, again) = (print(own), print(compact), print(own));
        let mut failures = Vec::new();
        if full != again {
            failures.push(format!("{theme}: the full layout's frame does not repeat"));
        }
        if full == small {
            failures.push(format!(
                "{theme}: draws its full layout in the place of its compact one"
            ));
        }
        failures
    });
    assert!(failures.is_empty(), "compact layouts:\n{}", failures.join("\n"));
}

// --- Charm lane (CH2 of the charm spec, docs/specs/charm.md) --------------------------------

/// Every dash's charm declaration passes the lane gate: a declared lane belongs to a fit-list
/// "yes", to its view, never to the hood for a 3D dash, comes with the dash's glance zones, and
/// its swept hull at the clamp both ways, plus 24 px, touches none of them. Every dash declares
/// no lane today, so this passes for all of them; it is the gate a dash's lane must pass.
#[test]
fn charm_lane_every_declared_lane_clears_the_glance_zones() {
    let failures: Vec<String> = REGISTRY
        .iter()
        .filter_map(|entry| {
            charm::check_lanes(entry.theme, &charm::declaration(entry.theme))
                .err()
                .map(|e| format!("{}: {e:?}", entry.theme.name()))
        })
        .collect();
    assert!(
        failures.is_empty(),
        "charm lanes that fail CH2:\n{}",
        failures.join("\n")
    );
}

/// The gate catches a lane that reaches a glance zone: a synthetic dash with the cockpit-left
/// lane and a speed readout just inside its swing fails, the same dash with its zones clear of
/// the swing passes.
#[test]
fn charm_lane_gate_fails_a_synthetic_dash_that_overlaps() {
    const CLEAR: &[charm::GlanceZone] = &[charm::GlanceZone {
        name: "gear",
        xywh: [-150.0, -260.0, 300.0, 360.0],
    }];
    const REACHED: &[charm::GlanceZone] = &[charm::GlanceZone {
        name: "speed",
        xywh: [-430.0, -150.0, 140.0, 90.0],
    }];
    let synthetic = charm::CharmDecl {
        cockpit: Some(charm::CharmLane::CockpitLeft),
        cockpit_glance: CLEAR,
        ..charm::CharmDecl::NONE
    };
    assert_eq!(charm::check_lanes(ClusterTheme::LiquidGlass, &synthetic), Ok(()));
    let overlapping = charm::CharmDecl {
        cockpit_glance: REACHED,
        ..synthetic
    };
    let err = charm::check_lanes(ClusterTheme::LiquidGlass, &overlapping);
    assert!(
        matches!(err, Err(charm::LaneError::Overlap { zone: "speed", .. })),
        "{err:?}"
    );
}

/// A 3D charm with no sprite atlas falls back to 2D: no assets folder, a folder without the
/// charm's atlas, and an atlas of the wrong size all load nothing.
#[test]
fn charm_sprites_fall_back_to_2d_when_missing_or_wrong() {
    let mut nk = NoopKit::new(false);
    let charm_id = fh6_core::CharmId::SapphireDrop;
    {
        let mut setup = nk.kit.setup(&nk.device, &nk.queue, None);
        assert_eq!(charm::load_atlas(&mut setup, charm_id), None, "no assets folder");
    }
    let dir = std::env::temp_dir().join(format!("fh6-charm-fallback-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    {
        let mut setup = nk.kit.setup(&nk.device, &nk.queue, Some(dir.as_path()));
        assert_eq!(charm::load_atlas(&mut setup, charm_id), None, "no atlas file");
    }
    let atlas = dir.join("charms").join(charm::asset_dir(charm_id)).join("sprites.png");
    fh6_kit::testing::RgbaImage {
        width: 4,
        height: 4,
        pixels: vec![255; 4 * 4 * 4],
    }
    .save_png(&atlas)
    .expect("write a wrong-size atlas");
    {
        let mut setup = nk.kit.setup(&nk.device, &nk.queue, Some(dir.as_path()));
        assert_eq!(charm::load_atlas(&mut setup, charm_id), None, "wrong size");
        // The pendant loads nothing either while sprites are not approved.
        let mut pendant = charm::Pendant::new(ClusterTheme::LiquidGlass);
        pendant.load_sprites(&mut setup);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A hanging charm's warm frames allocate nothing, each of the six charms in turn (the brand fob
/// with the custom name engraved), and with the charm off the pendant records nothing at all.
#[test]
fn charm_pendant_warm_frames_do_not_allocate() {
    let mut nk = NoopKit::new(true);
    let lane = charm::CharmDecl {
        cockpit: Some(charm::CharmLane::CockpitLeft),
        hood: Some(charm::CharmLane::HoodRight),
        ..charm::CharmDecl::NONE
    };
    use fh6_core::CharmId as C;
    let cases = [
        (ClusterTheme::LiquidGlass, C::SapphireDrop, View::Cockpit),
        (ClusterTheme::AmgMbuxSuperscreen, C::BrandFob, View::Cockpit),
        (ClusterTheme::DriftGlass, C::TsurikawaRing, View::Cockpit),
        (ClusterTheme::DriftGlass, C::Omamori, View::Cockpit),
        (ClusterTheme::PaganiHorologerie, C::TitaniumPiston, View::Cockpit),
        (ClusterTheme::AuroraVeil, C::PrismShard, View::Hood),
    ];
    let mut failures = Vec::new();
    for (theme, style, view) in cases {
        let entry = fh6_clusters::registry::resolve(theme);
        let drive = Drive::new(&nk, entry);
        let mut config = AppConfig {
            custom_driver_name: "TJX".into(),
            charm_swing: fh6_core::CharmSwing::Full,
            ..AppConfig::default()
        };
        config.set_charm(theme, true);
        config.set_charm_style(theme, style);
        let logo = Logo {
            custom_name: config.custom_driver_name.clone(),
            ..Logo::default()
        };
        let layout = placement::layout(theme, &config, &nk.tokens, view, TARGET);
        let mut pendant = charm::Pendant::new(theme).with_declaration(lane);
        let mut packet = base_packet();
        let frame = |pendant: &mut charm::Pendant, i: u32, packet: &mut FH6TelemetryData, config: &AppConfig| {
            charm_step(pendant, i, packet, config, &drive, &logo, view);
        };
        // Warm: glyphs into the atlas, caches filled.
        for i in 0..32 {
            frame(&mut pendant, i, &mut packet, &config);
            {
                let mut p = nk.kit.begin_frame(&layout);
                pendant.draw(&mut p, &logo);
            }
            if nk.kit.scene().missing_glyph_count() > 0 {
                let mut encoder = nk
                    .device
                    .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
                nk.kit.render(
                    &nk.device,
                    &nk.queue,
                    &mut encoder,
                    nk.target.view(),
                    OFFSCREEN_FORMAT,
                    TARGET,
                    1.0,
                );
                nk.queue.submit([encoder.finish()]);
                nk.kit.frame_submitted();
            }
        }
        assert!(pendant.shown(), "{theme:?} {style:?}: the charm hangs");
        let mut worst = 0;
        for i in 32..96 {
            let info = allocation_counter::measure(|| {
                frame(&mut pendant, i, &mut packet, &config);
                std::hint::black_box(pendant.animating());
                let mut p = nk.kit.begin_frame(&layout);
                pendant.draw(&mut p, &logo);
            });
            worst = worst.max(info.count_total);
        }
        if worst > 0 {
            failures.push(format!("{theme:?} {style:?}: {worst} heap allocations in a warm frame"));
        }
        let (lo, hi) = (pendant.pendulum().angle(), pendant.pendulum().fore());
        assert!(lo.is_finite() && hi.is_finite());
        // Off: nothing is recorded.
        config.set_charm(theme, false);
        frame(&mut pendant, 0, &mut packet, &config);
        assert!(!pendant.shown());
        {
            let _p = nk.kit.begin_frame(&layout);
        }
        let before = nk.kit.scene().fingerprint();
        {
            let mut p = nk.kit.begin_frame(&layout);
            pendant.draw(&mut p, &logo);
        }
        assert_eq!(nk.kit.scene().fingerprint(), before, "{theme:?}: off records nothing");
    }
    assert!(failures.is_empty(), "allocating charms:\n{}", failures.join("\n"));
}

/// One update of `pendant` at frame `i`, with the packet's lateral and longitudinal G swinging.
fn charm_step(
    pendant: &mut charm::Pendant,
    i: u32,
    packet: &mut FH6TelemetryData,
    config: &AppConfig,
    drive: &Drive,
    logo: &Logo,
    view: View,
) {
    packet.acceleration_x = 9.0 * (i as f32 * 0.07).sin();
    packet.acceleration_z = -6.0 * (i as f32 * 0.05).cos();
    let signals = fh6_kit::Signals::default();
    let input = fh6_kit::FrameInput {
        telemetry: packet,
        signals: &signals,
        dt: SEQUENCE_DT,
        t: i as f32 * SEQUENCE_DT,
        config,
        palette: &drive.palette,
        tokens: &drive.tokens,
        fonts: drive.fonts,
        logo,
        view,
        limiter_style: LimiterStyle::Strobe,
        reduced_flash: false,
    };
    pendant.update(&input);
}

// --- Car-aware revs (rev-limiter spec 5.5 item 8; G5 and the warm-frame rule) -----------------

/// The car-aware revs cases every dash is driven through: a model car's pull
/// (`fh6_core::shift_sim`) with what the overlay would know of it (a learned table, a profile's
/// limiter, gear count or no-cue flag), at limiters from 3,400 to 24,000 rpm.
fn car_aware_cases() -> Vec<(&'static str, SimCar, CarRevs)> {
    let learned = |car: SimCar, cut: f32, shift: f32, top: u8| LearnedRevs {
        car_ordinal: car.ordinal,
        cut_rpm: cut,
        shift_rpm: [shift; 10],
        max_gear_seen: car.gears,
        top_gear: top,
        ..LearnedRevs::default()
    };
    let profile = |car: SimCar, o: RevOverrides| CarRevs {
        car_ordinal: car.ordinal,
        overrides: o,
        ..CarRevs::default()
    };
    let screamer = SimCar::NA_SCREAMER;
    let gap = SimCar::DISPLAY_GAP;
    vec![
        (
            "learned na_screamer, top gear 7",
            screamer,
            CarRevs {
                car_ordinal: screamer.ordinal,
                learned: learned(screamer, 9_000.0, 8_600.0, 7),
                ..CarRevs::default()
            },
        ),
        (
            "display_gap, profile limiter 7,400 under EngineMaxRpm 8,000",
            gap,
            profile(
                gap,
                RevOverrides {
                    limiter_rpm: Some(7_400.0),
                    gear_count: Some(gap.gears),
                    ..RevOverrides::default()
                },
            ),
        ),
        (
            "diesel_governed, learned cut 3,400",
            SimCar::DIESEL_GOVERNED,
            CarRevs {
                car_ordinal: SimCar::DIESEL_GOVERNED.ordinal,
                learned: learned(SimCar::DIESEL_GOVERNED, 3_400.0, 2_950.0, 0),
                ..CarRevs::default()
            },
        ),
        (
            "ev_single, no shift cue",
            SimCar::EV_SINGLE,
            profile(
                SimCar::EV_SINGLE,
                RevOverrides {
                    no_shift_cue: true,
                    gear_count: Some(1),
                    ..RevOverrides::default()
                },
            ),
        ),
        (
            "hybrid_11k, profile limiter 24,000 and per-gear points",
            SimCar::HYBRID_11K,
            profile(
                SimCar::HYBRID_11K,
                RevOverrides {
                    limiter_rpm: Some(24_000.0),
                    shift_rpm_by_gear: [9_800.0, 9_900.0, 10_000.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
                    ..RevOverrides::default()
                },
            ),
        ),
    ]
}

/// Packets of a model car's pull: the first 15 s (several gears, the limiter and upshifts).
fn pull_packets(car: SimCar) -> Vec<FH6TelemetryData> {
    let mut d = SimDrive::new(car, SimScript::Pull);
    std::iter::from_fn(|| d.step(SEQUENCE_DT)).take(900).collect()
}

#[test]
fn car_aware_revs_stay_finite_and_warm_frames_do_not_allocate() {
    let cases: Vec<_> = car_aware_cases()
        .into_iter()
        .map(|(name, car, revs)| (name, revs, pull_packets(car)))
        .collect();
    let failures = for_each_dash(true, 2, |nk, entry| {
        let mut failures = Vec::new();
        let drive = Drive::new(nk, entry);
        let theme = entry.theme.name();
        for view in designed_views(entry) {
            let layout = placement::layout(entry.theme, &drive.config, &nk.tokens, view, TARGET);
            let ctx = drive.ctx(view);
            for (name, revs, packets) in &cases {
                let what = format!("{theme}, {view:?}, {name}");
                let mut cluster = nk.make(entry, true);
                let mut driver = Driver::with_revs(*revs);
                let warm = packets.len().saturating_sub(240);
                for (i, packet) in packets.iter().enumerate() {
                    let since = repairs();
                    driver.step(cluster.as_mut(), packet, &ctx, SEQUENCE_DT);
                    if i >= warm || i % 60 == 0 {
                        nk.draw_complete(cluster.as_ref(), &layout);
                        check_frame(nk, &format!("{what}, packet {i}"), since, &mut failures);
                    }
                }
                // The last 4 s again, slightly changed, measured.
                let mut worst = (0, 0);
                for (i, packet) in packets.iter().enumerate().skip(warm) {
                    let packet = FH6TelemetryData {
                        current_engine_rpm: packet.current_engine_rpm + 7.0,
                        speed_ms: packet.speed_ms * 1.003,
                        ..packet.clone()
                    };
                    let info = allocation_counter::measure(|| {
                        driver.step(cluster.as_mut(), &packet, &ctx, SEQUENCE_DT);
                        std::hint::black_box(cluster.animating());
                        let mut p = nk.kit.begin_frame(&layout);
                        cluster.draw(&mut p, &layout);
                    });
                    if info.count_total > worst.1 {
                        worst = (i, info.count_total);
                    }
                }
                if worst.1 > 0 {
                    failures.push(format!(
                        "{what}: {} heap allocations in warm packet {}",
                        worst.1, worst.0
                    ));
                }
            }
        }
        failures
    });
    assert!(failures.is_empty(), "car-aware revs failures:\n{}", failures.join("\n"));
}
