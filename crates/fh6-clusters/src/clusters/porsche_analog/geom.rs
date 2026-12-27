//! R1 study only. The shipping GEOM still describes the existing assets.
//! Cross-check the measurements against the independent Forge source like Gt7HoodPro.

const RECIPE: &str = include_str!("../../../../../tools/asset-forge/src/recipes/porsche_analog/board_r1.rs");

fn numbers<const N: usize>(name: &str) -> [f32; N] {
    let key = format!("const {name}:");
    let (_, tail) = RECIPE.split_once(&key).unwrap_or_else(|| panic!("missing {name}"));
    let (_, value) = tail.split_once('=').expect("missing value");
    let (values, _) = value.split_once(';').expect("unterminated const");
    let list = values.trim().strip_prefix('[').unwrap().strip_suffix(']').unwrap();
    let mut fields = list.trim_end().trim_end_matches(',').split(',');
    let out = std::array::from_fn(|_| fields.next().unwrap().trim().parse::<f32>().unwrap());
    assert!(fields.next().is_none(), "extra fields in {name}");
    out
}

#[test]
fn the_three_4k_frames_and_their_openings_match_the_recipe() {
    // Track, pipe root, pipe tip, wall foot, opening, lip, depth, width, floor and mouth.
    for (part, measured) in [
        ("TACH_R1", [189., 179., 202., 210., 221., 232., 135., 7., 462., 480.]),
        ("SIDE_R1", [122., 130., 145., 148., 161., 170., 99., 6., 342., 356.]),
        ("FAR_R1", [90., 96., 108., 110., 121., 128., 74., 5., 260., 272.]),
    ] {
        assert_eq!(numbers(part), measured, "{part}");
    }
}

#[test]
fn the_white_body_stops_ten_pixels_short_of_the_first_bar() {
    assert_eq!(numbers("DIAL_R1"), [130., 134., 174., 175., 188., 4., 0.6]);
    assert_eq!(numbers("CONE_R1"), [19., 8., 2.7]);
    let [start, sweep] = numbers("SCALE_R1");
    let [_, root, _, _, _, radius, ..] = numbers::<10>("TACH_R1");
    assert_eq!(root - 169.0, 10.0);
    // R2. Nine measured centroids in the 800 × 450 photo. Do not shift the bars
    // to the mouth's axis, which is higher in that photograph.
    let angles = [
        155.561, 184.455, 213.168, 241.920, 270.837, 299.527, 328.272, 356.991, 385.710,
    ];
    for (i, photo) in angles.into_iter().enumerate() {
        let angle = start + i as f32 * sweep / 8.0;
        let error = (angle - photo).to_radians().abs() * root;
        assert!(error < 0.01 * radius, "mark {i} misses by {error} px");
    }
}

/// Negative control for the R1 board. A direct scale copy of the digital GT3
/// graphic collides with the physical layout. No field is placed in the painter.
#[test]
fn directly_scaling_the_gt3_wells_overlaps_the_speed_unit() {
    let [_, _, _, _, _, radius, ..] = numbers::<10>("TACH_R1");
    // RESEARCH, photo 07. Median normalised centre radius, varied through
    // the observed range. Index the wells from one at the top of each side.
    for r in [1.10982, 1.11363, 1.11809] {
        for g in [-1.5, 0.0, 1.5] {
            // DIRECTION 2.1 and 2.4. The dial floor is fixed. The mouth
            // moves four pixels per g. The side unit is on its own floor.
            for (cx, cy) in [(0., -46.), (4. * g, -40.)] {
                let mut hits = Vec::new();
                for well in 1..=12 {
                    let angle = (-18.0 + 4.0 * (well - 1) as f32).to_radians();
                    let x = cx - r * radius * angle.cos();
                    let y = cy + r * radius * angle.sin();
                    if (-304.0..=-247.0).contains(&x) && (-43.0..=-25.0).contains(&y) {
                        hits.push(well);
                    }
                }
                // Centres only. Full field outlines can also clip on either side.
                assert_eq!(hits, [6], "radius {r}, attachment ({cx}, {cy})");
            }
        }
    }
}
