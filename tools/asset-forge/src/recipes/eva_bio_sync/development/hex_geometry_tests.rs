    #[test]
    fn a_regular_hexagon_has_the_right_apothem_and_circumradius() {
        for flat in [true, false] {
            let o = Outline::hexagon(0.0, 0.0, 22.0, flat);
            assert_eq!(o.points.len(), 6);
            for p in &o.points {
                assert!(((p[0] * p[0] + p[1] * p[1]).sqrt() - 22.0).abs() < 1e-3);
            }
            // Area of a regular hexagon: 3√3/2 r².
            assert!((o.area().abs() - 1.5 * 3f32.sqrt() * 22.0 * 22.0).abs() < 0.05);
        }
        // Flat-top: a corner on +x; pointy-top: a corner straight up or down.
        let f = Outline::hexagon(0.0, 0.0, 10.0, true);
        assert!(f.points.iter().any(|p| (p[0] - 10.0).abs() < 1e-3 && p[1].abs() < 1e-3));
        let t = Outline::hexagon(0.0, 0.0, 10.0, false);
        assert!(t
            .points
            .iter()
            .any(|p| p[0].abs() < 1e-3 && (p[1].abs() - 10.0).abs() < 1e-3));
    }

    #[test]
    fn a_doubled_wall_pair_is_twice_as_thick_and_the_sweep_closes_at_the_centre() {
        let a = 19.05;
        let scale = [1.0, 2.0, 1.0, 1.0, 2.0, 1.0];
        let m = hex_sweep(
            a,
            true,
            scale,
            &[(0.0, 0.0, 0), (0.0, 8.0, 0), (1.0, 8.0, 0), (1.0, 0.0, 0)],
            false,
        );
        assert_eq!(m.verts.len(), 24);
        assert_eq!(m.faces.len(), 18);
        // The inner ring (indices 12..18) sits 2 px in on the bottom flat (side 1) and 1 px in
        // on a slanted side (side 0).
        let inner = &m.verts[12..18];
        let reach = |n: [f32; 2]| inner.iter().map(|v| v[0] * n[0] + v[1] * n[1]).fold(f32::MIN, f32::max);
        assert!((reach(hex_normal(1, true)) - (a - 2.0)).abs() < 1e-3);
        assert!((reach(hex_normal(0, true)) - (a - 1.0)).abs() < 1e-3);
        let cap = hex_sweep(a, false, [1.0; 6], &[(0.0, 0.0, 0), (a, 3.0, 1)], true);
        assert_eq!(cap.verts.len(), 7);
        assert_eq!(cap.faces.len(), 6);
        assert!(cap.faces.iter().all(|f| f.len() == 3));
        assert_eq!(cap.faces.len(), cap.mats.len());
    }
