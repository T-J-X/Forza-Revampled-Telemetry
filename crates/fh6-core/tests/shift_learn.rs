//! Car-aware revs, rev-limiter spec 5.5 item 8: the learner against the six model cars of
//! `fh6_core::shift_sim` (and a retune), the race-off gate, zero allocation, and the
//! `shift_points.json` file (no BOM, builds per car, seed, a broken file left alone).
#![allow(
    clippy::expect_used,
    clippy::panic,
    reason = "test: a failed check should stop the test with its message"
)]

use fh6_core::shift_learn::{
    BuildSignature, LearnedRevs, ShiftLearner, ShiftPointsFile, ShiftPointsHandle, MAX_BUILDS_PER_CAR,
};
use fh6_core::shift_sim::{SimCar, SimDrive, SimScript};
use std::fs;
use std::path::PathBuf;

const DT: f32 = 1.0 / 60.0;

fn drive(learner: &mut ShiftLearner, mut d: SimDrive) -> LearnedRevs {
    let mut out = learner.learned();
    while let Some(p) = d.step(DT) {
        out = learner.update(&p);
    }
    out
}

fn sweeps(car: SimCar) -> LearnedRevs {
    let mut l = ShiftLearner::new();
    drive(&mut l, SimDrive::new(car, SimScript::Sweeps { repeats: 6 }))
}

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("fh6_shift_{tag}_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("temp dir");
    dir
}

#[test]
fn every_model_car_learns_its_cut_except_the_single_speed() {
    for car in SimCar::ALL {
        let l = sweeps(car);
        assert_eq!(l.car_ordinal, car.ordinal, "{}", car.name);
        assert_eq!(l.max_gear_seen, car.gears, "{}", car.name);
        if car.gears < 2 {
            assert_eq!(l.cut(), None, "{}: one gear never confirms a cut", car.name);
            continue;
        }
        let cut = l.cut().unwrap_or_else(|| panic!("{}: no cut learned", car.name));
        assert!(
            (cut - car.cut_rpm).abs() <= 0.01 * car.cut_rpm,
            "{}: learned cut {cut}, real {}",
            car.name,
            car.cut_rpm
        );
    }
}

#[test]
fn display_gap_learns_7400_not_its_engine_max() {
    let car = SimCar::DISPLAY_GAP;
    assert_eq!(car.engine_max_rpm, 8000.0);
    let cut = sweeps(car).cut().expect("cut learned");
    assert!((cut - 7400.0).abs() <= 50.0, "learned {cut}");
}

#[test]
fn each_learned_shift_point_is_within_100_rpm_of_the_model_crossover() {
    for car in SimCar::ALL {
        let l = sweeps(car);
        for g in 1..car.gears {
            let want = car.analytic_shift(g).expect("not the top gear");
            // The next gear must run where the crossing lands in it; a gear drag holds below that
            // has no data there, and the learner then gives no point (the chain falls back).
            let step = car.rpm_per_ms(g) / car.rpm_per_ms(g + 1);
            let Some(got) = l.shift_for(g) else {
                assert!(
                    want / step > drag_limited_rpm(car, g + 1) - 150.0,
                    "{} gear {g}: no point (analytic {want:.0})",
                    car.name
                );
                continue;
            };
            assert!(
                (got - want).abs() <= 100.0,
                "{} gear {g}: learned {got}, analytic {want:.0}",
                car.name
            );
        }
        assert_eq!(l.shift_for(car.gears), None, "{}: no point in the top gear", car.name);
    }
}

/// The rpm at which drag holds gear `gear` of `car` at full throttle (its top speed in that gear).
fn drag_limited_rpm(car: SimCar, gear: u8) -> f32 {
    let mut v = 1.0;
    while car.accel(gear, v) > 0.0 && v < 200.0 {
        v += 0.05;
    }
    (v * car.rpm_per_ms(gear)).min(car.cut_rpm)
}

#[test]
fn a_pull_learns_the_top_gear_and_the_ev_its_only_gear() {
    for car in SimCar::ALL {
        let mut learner = ShiftLearner::new();
        let l = drive(&mut learner, SimDrive::new(car, SimScript::Pull));
        assert_eq!(l.top_gear, car.gears, "{}: top gear", car.name);
        assert!(l.is_top_gear(car.gears), "{}", car.name);
        if car.gears > 1 {
            assert!(!l.is_top_gear(car.gears - 1), "{}", car.name);
        }
    }
}

#[test]
fn race_off_teaches_nothing() {
    for car in SimCar::ALL {
        let mut l = ShiftLearner::new();
        let out = drive(&mut l, SimDrive::new(car, SimScript::Sweeps { repeats: 2 }).race_off());
        assert!(!out.is_worth_saving(), "{}: {out:?}", car.name);
        assert_eq!(out.cut(), None);
        assert_eq!(out.top_gear, 0);
        assert_eq!(out.shift_rpm, [0.0; 10]);
    }
}

#[test]
fn cruising_teaches_no_cut_or_points() {
    let mut l = ShiftLearner::new();
    let out = drive(&mut l, SimDrive::new(SimCar::TURBO_PLATEAU, SimScript::Cruise));
    assert!(!out.is_worth_saving(), "{out:?}");
}

#[test]
fn the_learner_allocates_nothing() {
    // With a store, so the car-change lookup is measured too.
    let mut file = ShiftPointsFile::default();
    let car = SimCar::HYBRID_11K;
    let seed = sweeps(car);
    assert!(file.upsert(&seed, 1));
    let mut l = ShiftLearner::with_store(Some(ShiftPointsHandle::new(file)));
    let mut packets = Vec::new();
    for c in [car, SimCar::NA_SCREAMER, car] {
        let mut d = SimDrive::new(c, SimScript::Sweeps { repeats: 1 });
        while let Some(p) = d.step(DT) {
            packets.push(p);
        }
    }
    let info = allocation_counter::measure(|| {
        for p in &packets {
            std::hint::black_box(l.update(p));
        }
    });
    assert_eq!(info.count_total, 0, "the learner allocated");
}

#[test]
fn the_allocation_counter_sees_allocations() {
    let info = allocation_counter::measure(|| {
        std::hint::black_box(vec![0u8; 64]);
    });
    assert!(info.count_total >= 1);
}

#[test]
fn a_stored_table_seeds_the_car_and_a_retune_starts_fresh() {
    let car = SimCar::NA_SCREAMER;
    let learned = sweeps(car);
    let mut file = ShiftPointsFile::default();
    assert!(file.upsert(&learned, 10));
    let handle = ShiftPointsHandle::new(file);

    // The same car and build: the stored table is there from the first packet.
    let mut l = ShiftLearner::with_store(Some(handle.clone()));
    let first = SimDrive::new(car, SimScript::Cruise).step(DT).expect("a packet");
    let seeded = l.update(&first);
    assert_eq!(seeded.cut_rpm, learned.cut_rpm);
    assert_eq!(seeded.shift_rpm, learned.shift_rpm);
    assert_eq!(seeded.top_gear, learned.top_gear);

    // A retune with new limits is a new build: nothing carries over.
    let retuned = car.retuned(400.0);
    assert_ne!(
        BuildSignature::of(&SimDrive::new(retuned, SimScript::Cruise).step(DT).expect("packet")),
        learned.build
    );
    let mut l = ShiftLearner::with_store(Some(handle.clone()));
    let p = SimDrive::new(retuned, SimScript::Cruise).step(DT).expect("packet");
    let fresh = l.update(&p);
    assert_eq!(fresh.cut(), None, "a new build starts unlearned");
    let relearned = drive(&mut l, SimDrive::new(retuned, SimScript::Sweeps { repeats: 6 }));
    let cut = relearned.cut().expect("the retune learns its cut");
    assert!((cut - retuned.cut_rpm).abs() <= 0.01 * retuned.cut_rpm, "{cut}");
}

#[test]
fn a_retune_that_keeps_the_signature_drops_the_old_points() {
    // The stored table claims a cut 600 rpm higher than the car has, with the same signature.
    let car = SimCar::DISPLAY_GAP;
    let mut stale = sweeps(car);
    stale.cut_rpm = 8000.0;
    stale.shift_rpm = [7950.0; 10];
    let mut file = ShiftPointsFile::default();
    assert!(file.upsert(&stale, 1));
    let mut l = ShiftLearner::with_store(Some(ShiftPointsHandle::new(file)));
    let out = drive(&mut l, SimDrive::new(car, SimScript::Pull));
    let cut = out.cut().expect("cut");
    assert!(
        (cut - 7400.0).abs() <= 50.0,
        "the new cut replaces the stored one: {cut}"
    );
    assert!(
        out.shift_rpm.iter().all(|s| *s == 0.0 || *s <= cut),
        "the stale points are gone: {:?}",
        out.shift_rpm
    );
}

#[test]
fn the_file_has_no_bom_and_round_trips() {
    let dir = temp_dir("bom");
    let path = dir.join("shift_points.json");
    let mut file = ShiftPointsFile::default();
    assert!(file.upsert(&sweeps(SimCar::TURBO_PLATEAU), 42));
    file.save(&path).expect("saves");
    let bytes = fs::read(&path).expect("reads");
    assert!(!bytes.starts_with(&[0xEF, 0xBB, 0xBF]), "no BOM");
    let text = String::from_utf8(bytes).expect("UTF-8");
    assert!(text.contains(r#""Cars""#) && text.contains(r#""4122""#), "{text}");
    assert!(text.contains(r#""EngineMaxRpm": 7200"#), "{text}");
    let back = ShiftPointsFile::try_load(&path).expect("loads");
    assert_eq!(back, file);
    fs::remove_dir_all(&dir).ok();
}

#[test]
fn a_relearn_request_drops_the_current_cars_table_and_it_learns_again() {
    // The OSD's "relearn this car": the learner forgets the car it is on at its next packet.
    let store = ShiftPointsHandle::new(ShiftPointsFile::default());
    let mut learner = ShiftLearner::with_store(Some(store.clone()));
    let first = drive(
        &mut learner,
        SimDrive::new(SimCar::NA_SCREAMER, SimScript::Sweeps { repeats: 6 }),
    );
    assert!(first.cut().is_some(), "learned before the request");
    // Another car's request changes nothing.
    store.request_forget(first.car_ordinal + 1);
    let mut d = SimDrive::new(SimCar::NA_SCREAMER, SimScript::Sweeps { repeats: 6 });
    let packet = d.step(DT).expect("a packet");
    let kept = learner.update(&packet);
    assert_eq!(kept.cut(), first.cut(), "another car's relearn leaves this one");
    store.request_forget(first.car_ordinal);
    let forgotten = learner.update(&packet);
    assert_eq!(forgotten.car_ordinal, first.car_ordinal);
    assert_eq!(forgotten.build, first.build);
    assert!(forgotten.cut().is_none() && forgotten.top_gear == 0, "{forgotten:?}");
    assert!(forgotten.shift_rpm.iter().all(|s| *s == 0.0));
    assert_ne!(forgotten.revision, kept.revision, "a saver sees the change");
    let again = drive(&mut learner, d);
    assert_eq!(again.cut(), first.cut(), "and it learns the same cut again");
}

#[test]
fn a_car_keeps_at_most_four_builds_dropping_the_oldest() {
    let base = sweeps(SimCar::NA_SCREAMER);
    let mut file = ShiftPointsFile::default();
    for i in 0..6u64 {
        let mut b = base;
        b.build.engine_max_rpm += 100 * i as i32;
        assert!(file.upsert(&b, 100 + i));
    }
    let builds = file.cars.get(&base.car_ordinal).expect("car");
    assert_eq!(builds.len(), MAX_BUILDS_PER_CAR);
    assert!(builds.iter().all(|e| e.last_seen >= 102), "the two oldest went");
    assert!(file.forget(base.car_ordinal));
    assert!(file.cars.is_empty());
    assert!(
        !file.upsert(&LearnedRevs::default(), 1),
        "nothing learned, nothing stored"
    );
}

#[test]
fn the_seed_fills_builds_and_a_broken_file_is_not_replaced() {
    let dir = temp_dir("seed");
    let path = dir.join("shift_points.json");
    let seed_path = dir.join("shift_points.seed.json");
    let mut seed = ShiftPointsFile::default();
    let learned = sweeps(SimCar::DIESEL_GOVERNED);
    seed.upsert(&learned, 5);
    seed.save(&seed_path).expect("seed saves");
    // No main file yet: the seed's builds load.
    let loaded = ShiftPointsFile::load_with_seed(&path, Some(&seed_path)).expect("loads");
    assert_eq!(
        loaded.learned(learned.car_ordinal, learned.build).map(|l| l.cut_rpm),
        Some(learned.cut_rpm)
    );
    // A main file that does not parse is an error, so the saver never overwrites it.
    fs::write(&path, b"{ not json").expect("writes");
    assert!(ShiftPointsFile::load_with_seed(&path, Some(&seed_path)).is_err());
    fs::remove_dir_all(&dir).ok();
}

/// Prints what the learner makes of each model car (`cargo test -p fh6-core --test shift_learn
/// -- --ignored --nocapture report`), for tuning the model and reading a failure.
#[test]
#[ignore = "a report, not a check"]
fn report() {
    for car in SimCar::ALL {
        let top = car.gears;
        let k = car.rpm_per_ms(top);
        let mut v = 1.0;
        while car.accel(top, v) > 0.0 && v < 200.0 {
            v += 0.05;
        }
        println!(
            "{}: top gear {top} drag-limited at {:.0} rpm ({:.1} m/s), cut {}",
            car.name,
            v * k,
            v,
            car.cut_rpm
        );
        let s = sweeps(car);
        let mut learner = ShiftLearner::new();
        let p = drive(&mut learner, SimDrive::new(car, SimScript::Pull));
        println!("  sweeps: cut {} top {} max {}", s.cut_rpm, s.top_gear, s.max_gear_seen);
        println!("  pull:   cut {} top {} max {}", p.cut_rpm, p.top_gear, p.max_gear_seen);
        for g in 1..car.gears {
            println!(
                "  gear {g}: analytic {:?} learned {:?} (step {:.3})",
                car.analytic_shift(g).map(|x| x.round()),
                s.shift_for(g),
                car.rpm_per_ms(g) / car.rpm_per_ms(g + 1)
            );
        }
    }
}
