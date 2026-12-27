/// The unit outward normal of side `i` (0..6) of a regular hexagon in the y-down plane. A
/// flat-top hexagon has its corners at 0°, 60°, … and its sides facing 30°, 90°, …; a
/// pointy-top one is turned 30°: corners at 30°, 90°, … and sides facing 0°, 60°, ….
/// Side 1 of a flat-top hexagon is its bottom flat and side 4 its top flat.
#[must_use]
pub fn hex_normal(i: usize, flat_top: bool) -> [f32; 2] {
    let a = ((if flat_top { 30.0 } else { 0.0 }) + 60.0 * (i % 6) as f32).to_radians();
    [a.cos(), a.sin()]
}

/// The six corners of a hexagon whose side `i` lies `offsets[i]` px from the centre along
/// [`hex_normal`]`(i)`. Corner `i` joins side `i` and side `i + 1`. Six equal offsets `a` give
/// the regular hexagon of apothem `a` (circumradius `a / cos 30°`); unequal offsets make the
/// walls of one pair thicker while every corner stays mitred.
#[must_use]
pub fn hex_corners(offsets: [f32; 6], flat_top: bool) -> [[f32; 2]; 6] {
    let mut out = [[0.0; 2]; 6];
    for (i, o) in out.iter_mut().enumerate() {
        let j = (i + 1) % 6;
        let (na, nb) = (hex_normal(i, flat_top), hex_normal(j, flat_top));
        let (ca, cb) = (offsets[i], offsets[j]);
        let det = na[0] * nb[1] - na[1] * nb[0];
        *o = [(ca * nb[1] - cb * na[1]) / det, (na[0] * cb - nb[0] * ca) / det];
    }
    out
}

impl Outline {
    /// A regular hexagon of circumradius `r` (half the corner-to-corner size) centred on
    /// `(cx, cy)`, flat-top or pointy-top (see [`hex_normal`]).
    #[must_use]
    pub fn hexagon(cx: f32, cy: f32, r: f32, flat_top: bool) -> Self {
        let a = r * (PI / 6.0).cos();
        let points = hex_corners([a; 6], flat_top)
            .iter()
            .map(|p| [cx + p[0], cy + p[1]])
            .collect();
        Self { points }
    }
}

/// A hexagonal sweep, the hexagon's counterpart of a lathe profile: each profile point
/// `(d, z, slot)` is the hexagon whose side `i` is inset `d × side_scale[i]` px from a regular
/// hexagon of apothem `apothem`, at height `z` px; consecutive points are joined by one flat quad
/// per side, so walls, chamfers and lips stay mitred at the corners. A point inset to the centre
/// (`d ≥ apothem`) is one vertex that closes the sweep with a fan. `slot` is the material of the
/// band from that point to the next. Honeycomb cells, hexagonal capsules and bezels, hexagonal
/// pods and pillow caps are all sweeps (one hexagon set, shared with RevueltoCorsa).
#[must_use]
pub fn hex_sweep(apothem: f32, flat_top: bool, side_scale: [f32; 6], profile: &[(f32, f32, u8)], smooth: bool) -> Mesh {
    let mut m = Mesh {
        smooth,
        ..Mesh::default()
    };
    // Each ring: its first vertex index, and whether it is a single centre vertex.
    let mut rings: Vec<(u32, bool)> = Vec::with_capacity(profile.len());
    for &(d, z, _) in profile {
        let first = m.verts.len() as u32;
        if d >= apothem * 0.999 {
            m.verts.push([0.0, 0.0, z]);
            rings.push((first, true));
        } else {
            let offs: [f32; 6] = std::array::from_fn(|i| (apothem - d * side_scale[i]).max(0.0));
            for c in hex_corners(offs, flat_top) {
                m.verts.push([c[0], c[1], z]);
            }
            rings.push((first, false));
        }
    }
    for k in 0..profile.len().saturating_sub(1) {
        let ((a, a_centre), (b, b_centre)) = (rings[k], rings[k + 1]);
        let slot = profile[k].2;
        for j in 0..6u32 {
            let j1 = (j + 1) % 6;
            let face = match (a_centre, b_centre) {
                (false, false) => vec![a + j, a + j1, b + j1, b + j],
                (false, true) => vec![a + j, a + j1, b],
                (true, false) => vec![a, b + j1, b + j],
                (true, true) => continue,
            };
            m.faces.push(face);
            m.mats.push(slot);
        }
    }
    m
}
