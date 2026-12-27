use super::*;

/// Lower edge of the cockpit and the hood envelope.
const BOTTOM: [f32; 2] = [240.0, 180.0];

fn near(got: f32, wanted: f32, within: f32) -> bool {
    (got - wanted).abs() <= within
}

/// Half the road's width (m) at a lamp's place on the screen.
fn half_road(v: &RoadView, lamp: Vec2) -> f32 {
    let z = v.distance_at(lamp.y).expect("on the road");
    lamp.x * z / v.camera().fx
}

#[test]
fn forty_degrees_across_both_envelopes() {
    let (cockpit, hood) = (RoadView::cockpit(), RoadView::hood());
    assert!(near(cockpit.camera().fx, 1978.18, 0.01), "{}", cockpit.camera().fx);
    assert!(near(hood.camera().fx, 2417.78, 0.01), "{}", hood.camera().fx);
    let vertical = 2.0 * (280.0 / cockpit.camera().fy).atan().to_degrees();
    assert!(near(vertical, 16.11, 0.005), "{vertical}");
}

#[test]
fn the_road_starts_at_the_lower_edge() {
    let wanted = [(6.40, 2.33), (11.08, 4.03)];
    for ((v, bottom), (z, half)) in [RoadView::cockpit(), RoadView::hood()].iter().zip(BOTTOM).zip(wanted) {
        let got = v.distance_at(bottom).expect("below the horizon");
        assert!(near(got, z, 0.005), "{got}");
        // The lamps' lines, drawn on to the lower edge, end in its corners.
        assert!(near(half_road(v, v.lamp(Side::Right, 0.0)), half, 0.005));
    }
    // The brief's camera, its horizon at y -140.
    let brief = RoadView::new(focal(1440.0), -140.0, [vec2(720.0, 240.0), vec2(189.5, -40.0)]);
    assert!(near(brief.distance_at(240.0).expect("on the road"), 5.726, 0.001));
    assert!(near(half_road(&brief, vec2(720.0, 240.0)), 2.084, 0.001));
    assert!(near(vec2(720.0, 380.0).length(), 814.1, 0.05));
}

#[test]
fn the_ribbon_keeps_its_width_on_the_road() {
    let cam = *RoadView::cockpit().camera();
    for (z, wanted) in [(10.0, 316.5), (50.0, 63.3), (250.0, 12.7)] {
        let edge = |x| cam.project(vec3(x, 0.0, z)).expect("ahead").x;
        let width = edge(0.8) - edge(-0.8);
        assert!(near(width, wanted, 0.05), "{z} m: {width}");
    }
}

#[test]
fn the_lamps_run_straight_along_the_road() {
    for v in [RoadView::cockpit(), RoadView::hood(), RoadView::compact()] {
        let half = half_road(&v, v.lamp(Side::Right, 0.0));
        for i in 0..=20 {
            let along = i as f32 / 20.0;
            let (l, r) = (v.lamp(Side::Left, along), v.lamp(Side::Right, along));
            assert_eq!((l.x, l.y), (-r.x, r.y));
            assert!(near(half_road(&v, r), half, 0.01), "{along}: {}", half_road(&v, r));
        }
        // Equal steps of the revs are equal steps on the screen.
        let step = |i: u8| {
            let at = |i: u8| v.lamp(Side::Right, f32::from(i) / 10.0);
            (at(i + 1) - at(i)).length()
        };
        assert!((0..10).all(|i| near(step(i), step(0), 0.01)));
        assert_eq!(v.lamp(Side::Right, 7.0), v.lamp(Side::Right, 1.0));
    }
}

#[test]
fn gates_stand_on_the_road_below_the_gear() {
    let cockpit = RoadView::cockpit();
    for (z, base) in [(50.0, -56.5), (100.0, -78.2), (250.0, -91.3)] {
        let g = cockpit.gate([0.0, 0.0, z], 2.4, 1.0).expect("ahead");
        assert!(near(g.max.y, base, 0.05), "{z} m: {}", g.max.y);
    }
    let hood = RoadView::hood();
    for (z, base) in [(50.0, -6.8), (250.0, -49.4)] {
        let g = hood.gate([0.0, 0.0, z], 2.4, 1.0).expect("ahead");
        assert!(near(g.max.y, base, 0.05), "{z} m: {}", g.max.y);
    }
    // A gate lower than the eye never reaches the horizon, where the gear stands.
    for v in [cockpit, hood, RoadView::compact()] {
        for z in 1..400 {
            let g = v.gate([0.0, 0.0, z as f32], 2.4, 1.0).expect("ahead");
            assert!(g.min.y > v.camera().horizon_y, "{z} m");
        }
        assert!(v.gate([0.0, 0.0, -5.0], 2.4, 1.0).is_none(), "behind the car");
    }
}

#[test]
fn a_slide_turns_the_road_to_where_the_car_goes() {
    // The car moves 25 degrees to the right of its nose: the road leads off to the right.
    let cam = *RoadView::cockpit().camera();
    let ahead = Swing::new(25.0, 23.0).turn(vec3(0.0, 0.0, 20.0));
    assert!(near(ahead.x, 8.452, 0.001) && near(ahead.z, 18.126, 0.001), "{ahead:?}");
    assert!(near(cam.project(ahead).expect("ahead").x, 922.4, 0.1));
    let left = Swing::new(-10.0, 23.0).turn(vec3(0.0, 0.0, 20.0));
    assert!(left.x < 0.0, "{left:?}");

    // Never further than 25 degrees, not at all below 5 m/s, and nothing gets longer.
    let at = vec3(1.0, 0.5, 30.0);
    assert_eq!(Swing::new(80.0, 23.0), Swing::new(25.0, 23.0));
    assert_eq!(Swing::new(80.0, 5.0).turn(at), at);
    let turned = Swing::new(17.0, 23.0).turn(at);
    assert!(near(turned.x.hypot(turned.z), at.x.hypot(at.z), 1e-4) && turned.y == at.y);
    for hostile in [f32::NAN, f32::INFINITY] {
        assert_eq!(Swing::new(hostile, 23.0).turn(at), at);
        assert_eq!(Swing::new(20.0, hostile).turn(at), at);
    }
}

#[test]
fn the_distance_undoes_the_projection() {
    for v in [
        RoadView::of(View::Cockpit),
        RoadView::of(View::Hood),
        RoadView::compact(),
    ] {
        for z in [2.0, 6.4, 24.0, 250.0] {
            let p = v.camera().project(vec3(0.0, 0.0, z)).expect("ahead");
            let back = v.distance_at(p.y).expect("on the road");
            assert!(near(back, z, 0.01 * z), "{z} m: {back}");
        }
        for y in [v.camera().horizon_y, -1e9, f32::NAN] {
            assert_eq!(v.distance_at(y), None, "{y}");
        }
    }
}
