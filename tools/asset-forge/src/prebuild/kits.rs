//! The pre-build kits, one per dash not yet started, in CATALOG.md build order (2026-11-28).
//!
//! Drawn up from each brief's "Phase 6 assets" line and its hardware description. Rules held to:
//! SDXL only for organic surfaces (metals, twill, guilloché and anything exact are Blender);
//! nothing that depends on the layout (it waits for the dash's Penpot board); no Psychedelic or
//! Abstract figure (the dash's maths draws it); clear optical glass is computed in the kit
//! (`docs/specs/optics.md`), so lens normal and thickness bakes are not pre-built. Where a brief
//! gives a ring's diameter but not its width, the width here is a proposal, said so in `use_`;
//! the dash thread re-renders with its own number if step 1 finds another. Colours are linear.
//!
//! Dashes with nothing layout-independent to make have no kit: VisionSpatialGlass,
//! AmgMbuxSupersport, DriftGlass, ChronoMultiverse, BugattiTourbillon's cage,
//! WindshieldHud, F35HelmetHmd, AmgMbuxTrackPace, AuroraVeil, ArNavWayfinder, AmgMbuxClassic,
//! SynthwaveOutrun, Gt7ModularTripod, HarmonographDrive, DichroicLouvre, GeodesicWell,
//! IsochromaticLoadPath, Lightpainter, AeroPlasmaBlade, AeroSmokeTunnel,
//! TreadSeismograph, AbyssalShearBloom, HopfFibration, CarplayIsland,
//! VernierLoupe (procedural only, or waiting for step-1 frame grabs on the AMG dashes).
use super::liquid::Metal;
use super::luts::{CausticShape, FilterTint};
use super::surf::Surf;
use super::{Calc, Computed, Kit, Sprite, Strip, StudioEnv, Swatch, Tex};
use crate::hero::geom::{BezelSpec, Outline};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::texture::Recipe;

/// Dashes with a kit, in build order.
pub const ORDER: &[&str] = &[
    "kinetic_liquid_metal",
    "amg_mbux_superscreen",
    "amg_mbux_supersport",
    "valkyrie_lmp1",
    "skyline_r34_mfd",
    "cymatic_resonance_field",
    "vision_petals",
    "amg_one_f1",
    "carplay_island",
    "chrono_event_horizon",
    "gt3_rs_apogee",
    "glyph_dot_matrix",
    "gt7_cockpit_pro",
    "chrono_multiverse",
    "liquid_morph",
    "bugatti_tourbillon",
    "shibuya_chromatic_prisma",
    "f35_helmet_hmd",
    "gtr_nismo_mfd",
    "sim_input_trace",
    "lorenz_butterfly",
    "pagani_horologerie",
    "sapphire_mystery",
    "neural_cyber_synapse",
    "suminagashi_marble",
    "t50_floodlit",
    "lfa_v10_nurburgring",
    "hakosuka_s20",
    "sim_pit_wall",
    "kaleidoscope_mirror",
    "koenigsegg_gyro",
    "aperture_nine",
    "revuelto_corsa",
    "z_nismo_sport",
    "rack_focus",
    "golden_angle",
    "rattrapante_sector",
    "lumen_etch",
    "eva_bio_sync",
    "mclaren_slim_display",
    "bionic_spaceframe",
    "fibre_optic_corona",
    "star_sail_origami",
    "hyperbolic_tiles",
    "faraday_mandala",
];

/// A computed map.
const fn calc(name: &'static str, calc: Calc, use_: &'static str) -> Computed {
    Computed { name, calc, use_ }
}

/// The liquid-metal studio, shared by the liquid-metal dashes.
fn studio_pair() -> [Computed; 2] {
    [
        calc(
            "liquid_metal_studio_env",
            Calc::StudioEnv,
            "what the metal mirrors: the octahedral environment for the kit's reflection lookup (gain 16); turn it about the view axis with the G-light",
        ),
        calc(
            "liquid_metal_env_band",
            Calc::EnvBand,
            "the 256x1 HDR env band for 2D SDF metal shading (the brief's env-band LUT): index by the mirror direction's angle in the key plane",
        ),
    ]
}

const fn tex(name: &'static str, prompt: &'static str, negative: &'static str, seed: u64, use_: &'static str) -> Tex {
    Tex {
        recipe: Recipe {
            name,
            prompt,
            negative,
            seed,
        },
        size: (4096, 4096),
        tile_y: true,
        use_,
    }
}

const fn pano(name: &'static str, prompt: &'static str, negative: &'static str, seed: u64, use_: &'static str) -> Tex {
    Tex {
        recipe: Recipe {
            name,
            prompt,
            negative,
            seed,
        },
        size: (4096, 2048),
        tile_y: false,
        use_,
    }
}

const fn studio_env(
    name: &'static str,
    plate: &'static str,
    plate_radiance: f32,
    seed: u64,
    use_: &'static str,
) -> StudioEnv {
    StudioEnv {
        name,
        plate,
        plate_radiance,
        seed,
        use_,
    }
}

fn tile(name: &'static str, mat: Mat, use_: &'static str) -> Swatch {
    Swatch {
        name,
        mat: mat.named(name),
        disc: false,
        use_,
    }
}

fn disc(name: &'static str, mat: Mat, use_: &'static str) -> Swatch {
    Swatch {
        name,
        mat: mat.named(name),
        disc: true,
        use_,
    }
}

/// A machined ring of outer diameter `d` and radial `width`, with an optional dark well inside.
fn ring(name: &'static str, d: f32, width: f32, mats: [Mat; 4], well: Option<Mat>, use_: &'static str) -> Sprite {
    let r_out = d * 0.5;
    let r_in = r_out - width;
    let mut parts = Vec::new();
    if let Some(w) = well {
        parts.push(Part::face("well", [0.0, 0.0], 0.0, r_in + 1.0, w));
    }
    parts.push(Part::bezel("ring", [0.0, 0.0], 0.0, BezelSpec::ring(r_in, width), mats));
    Sprite {
        name,
        size: (d + 16.0).ceil(),
        parts,
        swing: true,
        use_,
    }
}

/// Four slots of one metal: polished chamfer, `top` finish, dark walls, polished outer chamfer.
fn metal_set(base: [f32; 3], top: Mat, tag: &str) -> [Mat; 4] {
    [
        mat::polished(base).named(&format!("{tag}_chamfer")),
        top.named(&format!("{tag}_top")),
        mat::brushed(metal::GUNMETAL).named(&format!("{tag}_wall")),
        mat::polished(base).named(&format!("{tag}_outer")),
    ]
}

/// An LED or lamp cap of diameter `d` in a piano-black collar: `_off` (smoked, unlit) and `_on`
/// (white diffuser lit at full strength; the kit tints it).
fn led_pair(name_off: &'static str, name_on: &'static str, d: f32, use_: &'static str) -> [Sprite; 2] {
    let r = d * 0.5 - 2.0;
    lamp_pair(name_off, name_on, d, use_, &|glow: f32, n: &str| {
        Part::dome(
            "cap",
            [0.0, 0.0],
            0.0,
            r,
            r * 0.42,
            0.0,
            [
                mat::led_cap([1.0, 1.0, 1.0], glow).set("radius", r).named(n),
                mat::piano_black(),
            ],
        )
    })
}

/// A faceted jewel lamp of diameter `d` (the period warning lamps): a pale crystal jewel the kit
/// tints, `_off` and `_on`, in the same black-chrome collar as [`led_pair`].
fn jewel_pair(name_off: &'static str, name_on: &'static str, d: f32, use_: &'static str) -> [Sprite; 2] {
    let r = d * 0.5 - 2.0;
    lamp_pair(name_off, name_on, d, use_, &|glow: f32, n: &str| {
        Part::jewel(
            "jewel",
            [0.0, 0.0],
            0.0,
            r,
            r * 0.38,
            r * 0.12,
            8,
            [
                mat::jewel([0.62, 0.6, 0.56], glow, r).named(n),
                mat::polished(metal::BLACK_CHROME).named("jewel_girdle"),
            ],
        )
    })
}

/// The off and lit sprites of one lamp in a black-chrome collar; `cap(glow, material_name)`
/// builds the lens.
fn lamp_pair(
    name_off: &'static str,
    name_on: &'static str,
    d: f32,
    use_: &'static str,
    cap: &dyn Fn(f32, &str) -> Part,
) -> [Sprite; 2] {
    let r = d * 0.5 - 2.0;
    let bezel = || {
        Part::ring(
            "collar",
            [0.0, 0.0],
            0.0,
            r,
            r + 2.0,
            2.0,
            mat::polished(metal::BLACK_CHROME).named("led_collar"),
        )
    };
    [
        Sprite {
            name: name_off,
            size: d + 8.0,
            parts: vec![bezel(), cap(0.0, "led_off")],
            swing: true,
            use_,
        },
        Sprite {
            name: name_on,
            size: d + 8.0,
            parts: vec![bezel(), cap(LED_ON_GLOW, "led_on")],
            swing: false,
            use_,
        },
    ]
}

/// Emission strength of a lit LED or lamp cap at the rim (over a dark die); the centre runs 2.2 times hotter
/// (`glow_strength` in the bpy builder). The cap is an opaque diffuser now, so the glow covers
/// its face (batch 2: a transmissive lens rendered transparent and only its rim showed).
const LED_ON_GLOW: f32 = 0.45;

/// ValkyrieLmp1's shoulder encoder (the dash thread's spec, 2026-11-28): a diamond-knurled ring
/// from r59 to r73 round a turned cap of r53, in a piano-black well of r92, all in dark red
/// anodise (sRGB 58, 30, 33). One sprite; the dash mirrors it for the two rings at (±604, 4).
fn valkyrie_encoder() -> Sprite {
    // sRGB 58, 30, 33 in linear light.
    let red = [0.0423, 0.0130, 0.0152];
    let anod = |m: Mat, n: &str| m.set("metallic", 0.5).set("coat", 1.0).set("coat_rough", 0.18).named(n);
    Sprite {
        name: "encoder_ring_knurled_184",
        size: 200.0,
        parts: vec![
            Part::face("well", [0.0, 0.0], 0.0, 92.0, mat::piano_black().named("encoder_well")),
            Part::ring(
                "knurl",
                [0.0, 0.0],
                0.0,
                59.0,
                73.0,
                7.0,
                anod(mat::knurled(red, 3.0, false), "encoder_knurl"),
            ),
            Part::dome(
                "cap",
                [0.0, 0.0],
                0.0,
                53.0,
                6.0,
                2.0,
                [anod(mat::spun(red), "encoder_cap"), anod(mat::polished(red), "encoder_cap_edge")],
            ),
        ],
        swing: true,
        use_: "the two shoulder encoders at (±604, 4) in 4K px (0.7 scale in the hood view): one sprite, mirrored; a 3 px diamond knurl on the ring's face",
    }
}

/// A domed cap of diameter `d` and height `h`.
fn cap(name: &'static str, d: f32, h: f32, mats: [Mat; 2], use_: &'static str) -> Sprite {
    Sprite {
        name,
        size: d + 12.0,
        parts: vec![Part::dome("cap", [0.0, 0.0], 0.0, d * 0.5, h, h * 0.15, mats)],
        swing: true,
        use_,
    }
}

/// The kit of one dash.
#[must_use]
#[allow(clippy::too_many_lines)]
pub fn kit(snake: &str) -> Option<Kit> {
    let k = match snake {
        "amg_mbux_superscreen" => Kit {
            key: "AmgMbuxSuperscreen",
            build: 8,
            computed: vec![
                calc("rain_streaks", Calc::RainStreaks(80_001), "v5 rain: 12 motion-blurred streaks (1 to 3 px wide, 64 to 256 px long), alpha on black; tint and scroll them in the kit"),
                calc("water_beads", Calc::WaterBeads(80_002), "v5 rain: 16 water beads of 8 to 24 px with a refraction rim and highlight, straight alpha"),
                calc("wet_asphalt_2048", Calc::SurfaceAt(Surf::WetAsphalt, 80_003, 2048), "v5 rain: seamless 2048 wet asphalt, dark and low contrast; albedo, height, normal and roughness (water in the troughs is glossy)"),
            ],
            notes: "Requested by the thread for v5 rain (28 Nov, 09:20). Computed, so clean and exactly seamless; no SDXL.",
            ..Kit::default()
        },
        "amg_mbux_supersport" => Kit {
            key: "AmgMbuxSupersport",
            build: 11,
            computed: vec![
                calc("fire_jet_band", Calc::FireBand(110_001), "the orange fire jets out of the halftone mesh along the two rev scales: a seamless 4096x1024 luminance band (colour it with the palette) and its _flow map so it can scroll and flicker"),
                calc("flame_front_loop", Calc::FlameFront(110_002), "the burning leading edge of each wall: 16-frame loop, 256x1024 per frame at runtime (2x master), luminance + alpha"),
                calc("fuse_line", Calc::FuseLine(110_005), "the burning rev line: a seamless 2048x128 crackling ember strip with a jagged bright core, luminance + alpha (TJX 09:22: the fire spark on the line)"),
                calc("fuse_sparks", Calc::Sparks(110_006), "16 small sparks spitting off the burning line, 64x64 at 1:1 (2x master), luminance + alpha"),
                calc("horizon_haze", Calc::Haze(110_003), "fog at the tunnel's end and faint clouds over the horizon: a seamless 4096x1024 luminance band"),
                calc(
                    "blue_perforated_panel",
                    Calc::Perforated(super::fx::Perf {
                        pitch: 32.0,
                        hole: 12.0,
                        chamfer: 3.0,
                        albedo: [0.006, 0.016, 0.060],
                        rough: 0.16,
                    }),
                    "tunnel ribs and floor if rendered in depth: glossy dark-blue anodised panel with a perfectly regular 32 px micro-perforation (albedo, normal, roughness)",
                ),
            ],
            deferred: vec!["the halftone dots, ribs and scales: procedural in the dash's code"],
            notes: "Requested by the thread (28 Nov, 09:13; TJX: \"We want very clean textures and animations\"). All computed from periodic noise and exact geometry: no grain, no speckle, no AI artefacts, exact tiles and an exact loop.",
            ..Kit::default()
        },
        "kinetic_liquid_metal" => Kit {
            key: "KineticLiquidMetal",
            build: 7,
            computed: [
                studio_pair().to_vec(),
                vec![
                    calc("chrome_matcap", Calc::Matcap(Metal::Chrome), "the chrome ribbon and any bare chrome: one lookup by view-space normal, Fresnel and studio included"),
                    calc("mercury_matcap", Calc::Matcap(Metal::Mercury), "the liquid-metal blob where the film has drained to nothing"),
                    calc("chrome_fresnel", Calc::Fresnel(Metal::Chrome), "bare chrome reflectance over cos theta, for shading with the environment map instead of the matcap"),
                    calc("mercury_fresnel", Calc::Fresnel(Metal::Mercury), "bare liquid-metal reflectance over cos theta"),
                    calc("oil_on_mercury_film", Calc::Film(1.47, Metal::Mercury), "the skin's colour: reflectance of an n = 1.47 oil film on liquid metal by thickness (Jeffreys drainage, 900 to 100 nm) and cos theta; multiply the mirrored studio by it"),
                    calc("oil_on_chrome_film", Calc::Film(1.47, Metal::Chrome), "the same film on solid chrome, for the ribbon where oil runs onto it"),
                ],
            ]
            .concat(),
            deferred: vec![
                "the metaball skin and its thickness field: computed live from the brief's equations (Jeffreys h = sqrt(mu s / (rho g t)), skin at sum q^2 / |x - c|^2 = 1), never a texture",
                "a polished chrome swatch: a smooth mirror has no surface texture to bake, so chrome_matcap and chrome_fresnel replace it",
            ],
            notes: "Everything here is computed on the CPU from measured optical constants (Cr: Johnson & Christy 1974; liquid Hg: Inagaki et al. 1981, the measured stand-in for the brief's liquid metal) and the analytic studio, so it is exact, has no seams or noise, and needs no GPU.",
            ..Kit::default()
        },
        "faraday_mandala" => Kit {
            key: "FaradayMandala",
            build: 73,
            computed: [
                studio_pair().to_vec(),
                vec![
                    calc("mercury_matcap", Calc::Matcap(Metal::Mercury), "the liquid-metal disc: shade the wave field's normal with one lookup"),
                    calc("mercury_fresnel", Calc::Fresnel(Metal::Mercury), "liquid-metal reflectance over cos theta, for shading with the environment map"),
                    calc("chrome_matcap", Calc::Matcap(Metal::Chrome), "the rim ring and the gear's still centre node if they are solid chrome"),
                ],
            ]
            .concat(),
            deferred: vec![
                "the Faraday wave field and its normals: the brief's exact zeta = A sqrt(eps) sum cos(k e_i x + phi_i) is cheaper live than any flipbook, and its amplitude follows the revs",
                "the rpm rim ring's hardware: its diameter comes from the layout",
            ],
            notes: "The brief's metal is galinstan (rho 6440, sigma 0.534); no measured galinstan constants are in the refractiveindex.info database, so liquid mercury (Inagaki et al. 1981), the other room-temperature liquid metal and close in reflectance, stands in. All maps are computed on the CPU, exact and seamless.",
            ..Kit::default()
        },
        "valkyrie_lmp1" => Kit {
            key: "ValkyrieLmp1",
            build: 9,
            computed: vec![
                calc("forged_carbon_marble", Calc::Surface(Surf::ForgedMarble, 90_002), "the yoke's forged-carbon marble (brief: albedo + normal, seamless): base colour, and a normal from its luminance"),
            ],
            sprites: vec![valkyrie_encoder()],
            deferred: vec!["the 1440x420 forged-carbon yoke with angled shoulders: shape needs the Penpot board"],
            notes: "Forged carbon is computed (chopped tow flakes laid along a flow field, exact tile; the SDXL marble failed review); the knurl is Blender, on the ring itself.",
            ..Kit::default()
        },
        "skyline_r34_mfd" => Kit {
            key: "SkylineR34Mfd",
            build: 12,
            computed: vec![
                calc("lcd_backlight_mura", Calc::Surface(Surf::LcdMura, 120_001), "modulation layer for the gear and speed LCD windows and the MFD tiles; the pixel grid stays procedural"),
                calc("diagonal_wear_streaks", Calc::Surface(Surf::WearStreaks, 120_002), "optional: faint wear over the MFD glass, fine streaks top left to bottom right at very low contrast (thread request, 28 Nov)"),
            ],
            sprites: vec![ring(
                "tach_ring_440",
                440.0,
                14.0,
                [
                    mat::polished(metal::CHROME).named("r34_chamfer"),
                    mat::matte([0.012, 0.012, 0.013]).named("r34_plastic").rough(0.55),
                    mat::matte([0.006, 0.006, 0.007]).named("r34_wall"),
                    mat::matte([0.012, 0.012, 0.013]).named("r34_outer").rough(0.55),
                ],
                None,
                "the 440 px tach ring: matte period black plastic with a polished inner chamfer (14 px width proposed; step 1 checks the R34 ring)",
            )],
            deferred: vec!["the MFD tile housings and the dial-face print: layout and text"],
            notes: "Period LCD and plastics.",
            ..Kit::default()
        },
        "cymatic_resonance_field" => Kit {
            key: "CymaticResonanceField",
            build: 14,
            textures: vec![tex(
                "cymatic_obsidian_plate",
                "macro photograph of fine matte black bead-blasted acoustic ceramic slate surface, subtle micro-pitted mineral grain, flat top-down view, even diffuse light, seamless tileable texture",
                "waves, ripples, rings, mandala, text, objects, lighting falloff, perspective, seams, blur, cartoon",
                140_002,
                "substrate mineral micro-grain under the resonant standing-wave plate; shared dither uses assets/glass/blue_noise_128.png",
            )],
            swatches: vec![tile(
                "anodised_chassis_tile",
                mat::anodised([0.022, 0.024, 0.028]),
                "dark bead-blasted anodised acoustic frame finish",
            )],
            computed: vec![calc(
                "membrane_sand_grain",
                Calc::Surface(Surf::PowderCoat, 140_001),
                "micro-grain overlay for the vibrating plate; shared blue-noise dither lives at assets/glass/blue_noise_128.png",
            )],
            deferred: vec!["the clamp boss and acoustic aperture ring: sized on the Penpot board"],
            notes: "Resonant plate surfaces; shared dither uses assets/glass/blue_noise_128.png.",
            ..Kit::default()
        },
        "vision_petals" => Kit {
            key: "VisionPetals",
            build: 15,
            textures: vec![
                pano(
                    "vision_studio_plate",
                    "360 degree equirectangular panorama of a dark minimalist glass photography studio at night, matte charcoal walls, distant soft diffused ceiling strip lights, quiet dark floor, low key, photographic, seamless left to right",
                    "people, car, text, logo, watermark, bright window, daylight, frame, border, vignette, cartoon, blurry",
                    150_101,
                    "2:1 cyclorama panorama behind the Blender studio emitters",
                ),
                tex(
                    "frosted_petal_grain",
                    "macro photograph of subtle acid-etched frosted clear silica mineral surface micro-grain, soft neutral grey scatter pattern, flat top-down view, even diffuse light, seamless tileable texture",
                    "flowers, petals, glass panel, text, objects, lighting falloff, perspective, seams, blur, cartoon",
                    150_002,
                    "subtle frost scatter noise sampled inside the optical glass shader",
                ),
            ],
            envs: vec![studio_env(
                "studio_env",
                "vision_studio_plate",
                0.30,
                150_201,
                "bespoke octahedral environment reflected by the frosted optical petals (gain 16)",
            )],
            swatches: vec![tile(
                "anodised_petal_rail",
                mat::anodised([0.032, 0.034, 0.038]),
                "dark bead-blasted titanium-grey trim under the floating glass cards",
            )],
            deferred: vec!["the glass petal shapes themselves: sized and curved on the Penpot board"],
            notes: "Bespoke Vision studio panorama + frosted silica grain; petal geometry waits for the board.",
            ..Kit::default()
        },
        "amg_one_f1" => Kit {
            key: "AmgOneF1",
            build: 16,
            textures: vec![tex(
                "amg_alcantara_cowl",
                "macro photograph of fine dark charcoal automotive micro-suede alcantara fabric, tight matte micro-fibres, subtle nap variation, flat top-down view, even diffuse light, seamless tileable texture",
                "stitching, seams, logo, text, leather pebbles, bright highlight, perspective, blur, cartoon",
                160_002,
                "cowl micro-suede surround behind the F1 carbon rim",
            )],
            computed: vec![
                calc("antiglare_matte_grain", Calc::Surface(Surf::Antiglare, 160_001), "labelled micro-grain over the screen face (luminance modulation of 4% at most); the pixel grid stays procedural"),
                calc("aluminium_fresnel_lut", Calc::Fresnel(Metal::Aluminium), "exact Rakic 1995 aluminium Fresnel reflectance LUT (256x1 linear)"),
            ],
            swatches: vec![tile("carbon_twill_rim", mat::carbon(12.0), "surface of the 780 px carbon rim arc (2x2 twill, 12 px tows)")],
            deferred: vec!["the housing, the rim arc and the F1 shift-light caps: need the Penpot layout and the cap pitch"],
            notes: "Twill carbon is Blender, never SDXL; cowl suede and anti-glare grain support the carbon surround.",
            ..Kit::default()
        },
        "carplay_island" => Kit {
            key: "CarplayIsland",
            build: 18,
            textures: vec![
                pano(
                    "carplay_studio_plate",
                    "360 degree equirectangular panorama of a dark architectural studio room at dusk, matte obsidian walls, overhead soft linear diffused lightboxes, subtle dark floor reflection, low key, photographic, seamless left to right",
                    "people, car, screen, icons, text, logo, watermark, daylight, vignette, cartoon, blurry",
                    180_101,
                    "2:1 architectural cyclorama behind the Blender studio emitters",
                ),
                tex(
                    "oleophobic_micro_smudge",
                    "macro photograph of faint matte oleophobic glass coating micro-texture on dark obsidian backing, barely visible smooth surface variation, flat top-down view, even diffuse light, seamless tileable texture",
                    "fingerprints, text, icons, border, bright glare, lighting falloff, perspective, seams, blur, cartoon",
                    180_002,
                    "subtle surface modulation over the floating glass pill",
                ),
            ],
            envs: vec![studio_env(
                "studio_env",
                "carplay_studio_plate",
                0.32,
                180_201,
                "bespoke octahedral environment for the CarPlay island glass bevels (gain 16)",
            )],
            swatches: vec![tile(
                "anodised_island_bezel",
                mat::anodised([0.020, 0.021, 0.024]),
                "deep anodised black-aluminium perimeter frame around the capsule",
            )],
            deferred: vec!["the floating capsule geometry and pill dividers: sized on the Penpot board"],
            notes: "Bespoke studio environment + dark anodised trim for the floating capsule.",
            ..Kit::default()
        },
        "chrono_event_horizon" => Kit {
            key: "ChronoEventHorizon",
            build: 19,
            textures: vec![tex(
                "accretion_shear_filaments",
                "macro photograph of fine sheared luminous smoke filaments all streaming in one horizontal direction, turbulent wisps of varied brightness on black, monochrome grey, flat top-down view, even diffuse light, seamless tileable texture",
                "vortex, spiral, galaxy, stars, text, objects, lighting falloff, perspective, seams, blur, cartoon",
                190_001,
                "greyscale shear texture wrapped polar onto the 1100x190 disk and tinted by the dash; the lensing itself is the dash's deflection table, never this texture",
            )],
            swatches: vec![tile(
                "black_chrome_ring_swatch",
                mat::polished(metal::BLACK_CHROME),
                "dark smoked PVD specular reference around the photon ring perimeter",
            )],
            computed: vec![
                calc("schwarzschild_lensing_lut", Calc::SchwarzschildTable, "512x512 RGBA16 linear LUT of Schwarzschild primary/secondary impact parameters b/r_s over r in [3,16] r_s, psi in [0,2pi] (Luminet i=78 deg)"),
                calc("keplerian_shear_flow", Calc::KeplerianShear, "polar Keplerian angular-velocity flow field (Omega proportional to r^-1.5, 4096^2 master / 1024^2 runtime)"),
            ],
            notes: "Accretion filaments plus exact CPU Schwarzschild geodesic and Keplerian shear tables.",
            ..Kit::default()
        },
        "gt3_rs_apogee" => {
            let ti = metal_set(metal::TITANIUM, mat::spun(metal::TITANIUM), "apogee");
            let mut s = vec![ring(
                "rev_counter_ring_500",
                500.0,
                22.0,
                ti,
                None,
                "the 500 px machined titanium rev-counter ring, no hub (22 px width proposed)",
            )];
            s.extend(led_pair("docking_light_off", "docking_light_on", 30.0, "the 12 docking lights on the 760x30 strip: 30 px caps, unlit and lit"));
            Kit {
                key: "Gt3RsApogee",
                build: 20,
                textures: vec![
                    tex(
                        "mli_foil_crinkle_height",
                        "macro photograph of crumpled thin insulation foil, dense random crinkles and soft folds, uniform mid grey, relief only, flat top-down view, even diffuse light, seamless tileable texture",
                        "gold colour, metallic reflections, text, objects, lighting falloff, perspective, seams, blur, cartoon",
                        200_001,
                        "height only: the dash's gold-foil backing shades it with Johnson & Christy Gold (SDXL never draws the metal)",
                    ),
                    tex(
                        "star_field_tile",
                        "photograph of a faint star field in deep black space, sparse dim stars of varied brightness, no nebula, seamless tileable texture",
                        "planets, nebula, galaxy, spacecraft, text, objects, perspective, seams, blur, cartoon",
                        200_003,
                        "environment for reflections in the titanium and gold (a tile, not a figure)",
                    ),
                ],
                computed: vec![
                    calc("heat_shield_tile_coating", Calc::Surface(Surf::CeramicCoating, 200_004), "surface of the side parts; the tile grid itself is geometry (seed 200004: 200002 drew a 2x2 tile grid into the texture)"),
                    calc("gold_fresnel_lut", Calc::Fresnel(Metal::Gold), "exact Johnson & Christy 1972 gold Fresnel reflectance LUT (256x1 linear) for MLI thermal foil"),
                    calc("gold_matcap", Calc::Matcap(Metal::Gold), "liquid/foil gold matcap in the studio rig (4096^2 master / 1024^2 sRGB runtime)"),
                ],
                sprites: s,
                deferred: vec!["the attitude ball and its Ø300 gimbal cage: layout-dependent markings settle against the Penpot board"],
                notes: "Space-instrument materials for an out-of-this-world GT3 RS dash; attitude ball and Ø300 gimbal cage excluded per PREBUILD.md.",
                ..Kit::default()
            }
        },
        "glyph_dot_matrix" => Kit {
            key: "GlyphDotMatrix",
            build: 21,
            textures: vec![tex(
                "polycarbonate_diffuser_grain",
                "macro photograph of fine matte dark smoked polycarbonate diffuser sheet micro-grain, uniform subtle frosted texture, flat top-down view, even diffuse light, seamless tileable texture",
                "dots, grid, LED, pixels, text, objects, lighting falloff, perspective, seams, blur, cartoon",
                210_001,
                "micro-frosted polycarbonate diffuser sheet behind the dot-matrix contrast window",
            )],
            swatches: vec![tile(
                "smoked_filter_substrate",
                mat::enamel([0.008, 0.008, 0.010]),
                "dark smoked optical filter surface substrate",
            )],
            computed: vec![
                calc("led_dot_halo_red", Calc::LedDotHalo(FilterTint::RedLongpass), "256x1 radial LED dot halo PSF through red longpass contrast filter"),
                calc("led_dot_halo_neutral", Calc::LedDotHalo(FilterTint::Neutral20), "256x1 radial LED dot halo PSF through ND 20% contrast filter"),
                calc("led_dot_halo_amber", Calc::LedDotHalo(FilterTint::Amber), "256x1 radial LED dot halo PSF through amber contrast filter"),
                calc("led_dot_halo_clear", Calc::LedDotHalo(FilterTint::Clear), "256x1 radial LED dot halo PSF through clear optical window"),
                calc("contrast_filter_tints", Calc::ContrastFilterTints, "256x4 combined spectral contrast-filter PSF atlas (4 rows)"),
            ],
            deferred: vec!["the 7x5 glyph matrix layout and dot pitch: determined by the Penpot board"],
            notes: "Spectral LED dot halo PSFs and smoked polycarbonate diffuser.",
            ..Kit::default()
        },
        "chrono_multiverse" => Kit {
            key: "ChronoMultiverse",
            build: 23,
            textures: vec![tex(
                "cosmic_void_particulate",
                "macro photograph of ultra-fine dark volcanic mineral dust and muted basalt speckle on deep black matte stone, no nebula, flat top-down view, even diffuse light, seamless tileable texture",
                "stars, planets, galaxy, vortex, text, objects, lighting falloff, perspective, seams, blur, cartoon",
                230_001,
                "subtle dark particulate ground behind the ferrofluid & gravitational arc",
            )],
            swatches: vec![tile(
                "titanium_void_ring",
                mat::brushed(metal::TITANIUM),
                "turned dark titanium surface grain",
            )],
            computed: vec![
                calc("ferrofluid_fresnel_lut", Calc::Fresnel(Metal::Ferrofluid), "exact Maxwell-Garnett EMA ferrofluid Fresnel reflectance LUT (phi=0.118)"),
                calc("ferrofluid_matcap", Calc::Matcap(Metal::Ferrofluid), "ferrofluid liquid matcap in the studio rig (4096^2 master / 1024^2 runtime)"),
                calc("schwarzschild_lensing_lut", Calc::SchwarzschildTable, "512x512 RGBA16 Schwarzschild null-geodesic image table"),
            ],
            deferred: vec!["the split multiverse frame rings: sized on the Penpot board"],
            notes: "Ferrofluid Maxwell-Garnett EMA LUTs, Schwarzschild geodesic LUT and cosmic basalt ground.",
            ..Kit::default()
        },
        "liquid_morph" => Kit {
            key: "LiquidMorph",
            build: 24,
            textures: vec![
                pano(
                    "liquid_morph_studio_plate",
                    "360 degree equirectangular panorama of a large dark automotive studio at night, matte black walls and ceiling, soft overhead strip lights and cool rim bounce, dark glossy floor, low key, photographic, seamless left to right",
                    "people, car, text, logo, watermark, bright window, daylight, vignette, cartoon, blurry",
                    240_101,
                    "2:1 cyclorama panorama behind the Blender studio emitters",
                ),
                tex(
                    "caustic_pool_floor_grain",
                    "macro photograph of fine dark wet basalt slate stone micro-grain, subtle organic mineral pores, flat top-down view, even diffuse light, seamless tileable texture",
                    "ripples, water drops, caustic, text, objects, lighting falloff, perspective, seams, blur, cartoon",
                    240_002,
                    "dark wet slate substrate beneath the sapphire refractive caustic",
                ),
            ],
            envs: vec![studio_env(
                "studio_env",
                "liquid_morph_studio_plate",
                0.30,
                240_201,
                "bespoke octahedral environment reflected by the morphing liquid-metal and sapphire meniscus (gain 16)",
            )],
            computed: vec![
                calc("young_laplace_profile", Calc::YoungLaplace, "4096x1 16-bit linear Young-Laplace sessile macrodrop profile LUT (Bo=1.0, 90 deg)"),
                calc("sapphire_caustic_dome_0", Calc::SapphireCaustic(CausticShape::Dome, 0), "CPU Snell caustic through unit sapphire dome at rest (0 deg), 4096^2 master / 1024^2 runtime"),
                calc("sapphire_caustic_dome_p25", Calc::SapphireCaustic(CausticShape::Dome, 25), "CPU Snell caustic through unit sapphire dome tilted +25 deg, 4096^2 master / 1024^2 runtime"),
                calc("sapphire_caustic_dome_m25", Calc::SapphireCaustic(CausticShape::Dome, -25), "CPU Snell caustic through unit sapphire dome tilted -25 deg, 4096^2 master / 1024^2 runtime"),
                calc("sapphire_caustic_puddle_0", Calc::SapphireCaustic(CausticShape::Puddle, 0), "CPU Snell caustic through flat-topped sapphire sessile puddle at rest, 4096^2 master / 1024^2 runtime"),
                calc("mercury_fresnel_lut", Calc::Fresnel(Metal::Mercury), "exact mercury Fresnel reflectance LUT (256x1 linear)"),
                calc("ferrofluid_matcap", Calc::Matcap(Metal::Ferrofluid), "ferrofluid liquid matcap in the studio rig"),
            ],
            notes: "Young-Laplace sessile macrodrop LUT, multi-tilt sapphire Snell caustics, and bespoke Blender studio.",
            ..Kit::default()
        },
        "bugatti_tourbillon" => Kit {
            key: "BugattiTourbillon",
            build: 25,
            textures: vec![tex(
                "slate_mineral_backdrop",
                "macro photograph of deep anthracite dark slate mineral grain, subtle fine matte micro-crystalline texture, flat top-down view, even diffuse light, seamless tileable texture",
                "gears, metal, text, objects, lighting falloff, perspective, seams, blur, cartoon",
                250_001,
                "deep matte anthracite mineral backdrop behind the skeletonised horology bridges",
            )],
            swatches: vec![
                tile("brushed_steel_linear", mat::brushed(metal::STEEL), "the bridges' base albedo and roughness (20% luminance at most in the kit)"),
                tile("cotes_de_geneve_stripes", mat::guilloche(metal::STEEL, "stripes", 12.0), "Côtes de Genève striped bridge finish (12 px stripe pitch)"),
                tile("perlage_mainplate", mat::guilloche(metal::NICKEL, "perlage", 16.0), "overlapping circular-brushed perlage mainplate recess (16 px rosette pitch)"),
                tile("tapisserie_bridge", mat::guilloche(metal::GUNMETAL, "tapisserie", 10.0), "unrotated truncated-pyramid tapisserie bridge surface (10 px pitch)"),
                tile("fly_cut_alu_chamfer", mat::fly_cut(metal::ALUMINIUM, 10.0), "circular arc-milled fly-cut chamfer & bezel face"),
            ],
            sprites: vec![cap(
                "jewel_lens_30",
                30.0,
                9.0,
                [mat::jewel([0.42, 0.012, 0.03], 0.0, 15.0).named("jewel_ruby"), mat::polished(metal::STEEL).named("jewel_setting")],
                "the 11 jewels on the 30x740 strip and the jewel bearings: a faceted ruby jewel (opaque body, glassy coat) in a polished steel setting, tinted at run time",
            )],
            computed: vec![
                calc("gold_fresnel_lut", Calc::Fresnel(Metal::Gold), "exact Johnson & Christy gold Fresnel reflectance LUT (256x1 linear)"),
                calc("chrome_fresnel_lut", Calc::Fresnel(Metal::Chrome), "exact Johnson & Christy chrome Fresnel reflectance LUT (256x1 linear)"),
            ],
            deferred: vec!["the 210 px tourbillon cage glTF: part of the dash's 15k-triangle budget and its motion"],
            notes: "Horology watch finishes (Côtes de Genève, perlage, tapisserie, fly-cut) ready; 210 px cage glTF waits for the dash thread.",
            ..Kit::default()
        },
        "shibuya_chromatic_prisma" => Kit {
            key: "ShibuyaChromaticPrisma",
            build: 26,
            textures: vec![
                pano(
                    "shibuya_studio_plate",
                    "360 degree equirectangular panorama of a dark rain-slicked Tokyo street canyon at night, wet obsidian asphalt, distant blurred cyan magenta amber neon reflections in haze, low key, photographic, seamless left to right",
                    "people, car, text, readable signs, logo, watermark, daylight, vignette, cartoon",
                    260_101,
                    "2:1 Shibuya wet-night cyclorama panorama reflected in the prism edges",
                ),
                tex(
                    "wet_asphalt_grain",
                    "macro photograph of dark wet rain-slicked asphalt aggregate surface, fine dark mineral stones with damp specular pores, flat top-down view, even diffuse light, seamless tileable texture",
                    "road lines, puddle border, text, objects, lighting falloff, perspective, seams, blur, cartoon",
                    260_004,
                    "dark wet aggregate texture supporting the mirror-ripple asphalt surface",
                ),
            ],
            envs: vec![studio_env(
                "studio_env",
                "shibuya_studio_plate",
                0.35,
                260_201,
                "bespoke octahedral Shibuya rain-night environment reflected by the dispersive glass prism (gain 16)",
            )],
            computed: vec![
                calc("wet_asphalt_ripple", Calc::Surface(Surf::WetAsphalt, 260_001), "greyscale height for the mirror-ripple normal map"),
                calc("rain_streaks", Calc::RainStreaks(260_002), "12 rain-streak sprites in 16x256 cells for wet optical overlay"),
                calc("water_beads", Calc::WaterBeads(260_003), "16 micro water-bead sprites (4x4 sheet) over prism bevels"),
            ],
            // Liquid Glass asset orchestrator, 2026-12-01: the brief's 15-pod crown strip at 36 px
            // (RESEARCH.md LIBRARY GAP), unless the board takes the shared 32 px caps.
            sprites: led_pair(
                "pod_cap_36_off",
                "pod_cap_36_on",
                36.0,
                "the 15-pod crown strip: 36 px caps, unlit (smoked) and lit (white diffuser the kit tints with the spectrum colour of each pod)",
            )
            .to_vec(),
            notes: "Shibuya wet-night panorama + studio env, wet asphalt ripple, rain streaks and micro water beads; crown-strip caps. The prism dispersion is the dash's optics.",
            ..Kit::default()
        },
        "f35_helmet_hmd" => Kit {
            key: "F35HelmetHmd",
            build: 28,
            textures: vec![tex(
                "composite_helmet_resin_grain",
                "macro photograph of dark aerospace matte composite resin micro-grain, subtle fine matte mineral weave noise, flat top-down view, even diffuse light, seamless tileable texture",
                "helmet, visor, carbon pattern, text, objects, lighting falloff, perspective, seams, blur, cartoon",
                280_002,
                "subtle dark matte aerospace composite backing grain",
            )],
            swatches: vec![
                tile("dark_composite_shell", mat::carbon(10.0), "2x2 aerospace matte twill composite swatch"),
                tile("anodised_visor_rail", mat::anodised([0.022, 0.024, 0.028]), "dark anodised helmet rail trim"),
            ],
            computed: vec![
                calc("hmd_stroke_glow", Calc::HmdStrokeGlow, "256x1 16-bit linear collimated HMD phosphor stroke PSF (2 px stroke, 6 px reach)"),
                calc("antiglare_matte_grain", Calc::Surface(Surf::Antiglare, 280_001), "visor optical micro-grain (<=4% luminance modulation)"),
            ],
            deferred: vec!["the visor plate curvature and conformal HUD frame: layout-dependent on the Penpot board"],
            notes: "Collimated HMD phosphor stroke PSF and aerospace composite surfaces; visor plate excluded per PREBUILD.md.",
            ..Kit::default()
        },
        "gtr_nismo_mfd" => Kit {
            key: "GtrNismoMfd",
            build: 30,
            textures: vec![tex(
                "nismo_alcantara_cowl",
                "macro photograph of dark charcoal suede alcantara fabric with subtle matte micro-nap, flat top-down view, even diffuse light, seamless tileable texture",
                "stitching, red stripe, logo, text, seams, perspective, blur, cartoon",
                300_002,
                "R35 binnacle cowl micro-suede surround texture",
            )],
            swatches: vec![
                tile("carbon_twill_surround", mat::carbon(10.0), "the meter surround (2x2 twill)"),
                tile("fly_cut_alu_trim", mat::fly_cut(metal::ALUMINIUM, 10.0), "circular fly-cut alloy highlight ring around the MFD bevels"),
            ],
            sprites: vec![ring(
                "tach_ring_460",
                460.0,
                26.0,
                metal_set(metal::ALUMINIUM, mat::machined_alu(), "gtr"),
                None,
                "the 460 px chronograph-style tach ring: machined alloy top, polished chamfers (26 px width matching R35 bezel)",
            )],
            computed: vec![
                calc("antiglare_matte_grain", Calc::Surface(Surf::Antiglare, 300_001), "anti-glare MFD screen micro-grain"),
                calc("aluminium_fresnel_lut", Calc::Fresnel(Metal::Aluminium), "exact Rakic 1995 aluminium Fresnel reflectance LUT (256x1 linear)"),
            ],
            notes: "R35 chronograph ring fixed to 26 px width; twill carbon, fly-cut alloy, alcantara cowl and anti-glare grain.",
            ..Kit::default()
        },
        "sim_input_trace" => Kit {
            key: "SimInputTrace",
            build: 31,
            textures: vec![tex(
                "etched_antiglare_glass",
                "macro photograph of acid-etched anti-glare display glass micro-sparkle grain on dark charcoal ground, ultra-fine uniform frosted silica texture, flat top-down view, even diffuse light, seamless tileable texture",
                "grid, lines, waves, text, objects, lighting falloff, perspective, seams, blur, cartoon",
                310_001,
                "organic acid-etched anti-glare glass micro-sparkle overlay for the trace cover window",
            )],
            computed: vec![
                calc("antiglare_matte_grain", Calc::Surface(Surf::Antiglare, 160_001), "labelled micro-grain over the screen face (luminance modulation of 4% at most); the pixel grid stays procedural"),
                calc("aluminium_fresnel_lut", Calc::Fresnel(Metal::Aluminium), "exact Rakic 1995 aluminium Fresnel reflectance LUT (256x1 linear)"),
            ],
            swatches: vec![tile(
                "dark_anodised_carrier",
                mat::anodised([0.0232, 0.0252, 0.0296]),
                "the LED carrier and the trace window's frame edge",
            )],
            sprites: led_pair("shift_led_32_off", "shift_led_32_on", 32.0, "16 LEDs on 780x32: 32 px caps, tinted go / warning / shift by the kit").to_vec(),
            strips: vec![Strip {
                name: "anodised_edge_trim",
                size: (4096.0, 64.0),
                parts: vec![Part::extrude(
                    "edge_rail",
                    Outline::rrect(0.0, 0.0, 4200.0, 44.0, 4.0, 4),
                    0.0,
                    8.0,
                    4.0,
                    mat::anodised([0.0232, 0.0252, 0.0296]).named("anodised_trim"),
                )],
                swing: true,
                use_: "4096x64 X-seamless chamfered dark anodised frame-edge strip for the trace window (rest + 2 swing keys)",
            }],
            notes: "Sim-wheel shift LEDs, etched anti-glare cover glass, and 4096x64 chamfered anodised window trim strip.",
            ..Kit::default()
        },
        "lorenz_butterfly" => Kit {
            key: "LorenzButterfly",
            build: 33,
            computed: vec![
                calc("pad_rim_powder_coat", Calc::Surface(Surf::PowderCoat, 330_001), "labelled grain on the rims of the true-black pads (the gear pad and the speed pad); the attractor is the dash's RK4"),
            ],
            ..Kit::default()
        },
        "pagani_horologerie" => Kit {
            key: "PaganiHorologerie",
            build: 34,
            swatches: vec![
                tile("clous_de_paris_p12", mat::guilloche(metal::STEEL, "clous", 12.0), "the dial faces, raked by the G light (14 alpha at most)"),
                disc("rose_guilloche_p24", mat::guilloche(metal::STEEL, "rose", 24.0), "the secondary guilloché zone (the brief's barleycorn, as the library's rose pattern)"),
                tile("black_anodised_alu", mat::anodised([0.007, 0.007, 0.008]), "the tonneau case chamfer"),
            ],
            sprites: vec![cap(
                "polished_steel_matcap",
                1000.0,
                500.0,
                [mat::polished(metal::STEEL).set("world", 1.0).named("matcap_steel"), mat::polished(metal::STEEL).named("matcap_collar")],
                "a 1000 px polished steel hemisphere under a bright studio world: the matcap for the hands and screws",
            )],
            ..Kit::default()
        },
        // Liquid Glass asset orchestrator, 2026-12-01 (RESEARCH.md LIBRARY GAP): the applied-lume
        // index plot. The disc and the cabochon are the kit's optical glass and are not pre-built.
        "sapphire_mystery" => {
            // Day colour #E3EBC4 (sRGB) in linear light; a 24 px plot domed 3 px high.
            let day = [0.768, 0.831, 0.552];
            let plot = |name: &'static str, glow: f32, swing: bool, use_: &'static str| {
                let paint = mat::lume(day, glow).set("emit", vec![1.0_f32, 1.0, 1.0]).named(name);
                Sprite {
                    name,
                    size: 36.0,
                    parts: vec![Part::dome("plot", [0.0, 0.0], 0.0, 12.0, 3.0, 0.45, [paint, mat::lume(day, 0.0).named("lume_edge")])],
                    swing,
                    use_,
                }
            };
            Kit {
                key: "SapphireMystery",
                build: 35,
                sprites: vec![
                    plot(
                        "lume_index_24_off",
                        0.0,
                        true,
                        "optional applied Super-LumiNova index plot, 24 px at 1:1, unlit: its day colour #E3EBC4, so unlit indices read as physical plots over the cockpit",
                    ),
                    plot(
                        "lume_index_24_on",
                        0.45,
                        false,
                        "the same plot lit: white emission the kit tints with the lume role (nightGreen by default)",
                    ),
                ],
                notes: "The invisible disc and the domed cabochon are clear optical glass computed by the kit (optics.md); only the lume plot is pre-built.",
                ..Kit::default()
            }
        }
        "neural_cyber_synapse" => Kit {
            key: "NeuralCyberSynapse",
            build: 37,
            computed: vec![
                calc("soma_membrane_grain", Calc::Surface(Surf::Membrane, 370_001), "optional modulation inside the 260 px soma (a gradient is the fallback); the nerve front is the dash's Nagumo model"),
            ],
            ..Kit::default()
        },
        "suminagashi_marble" => Kit {
            key: "SuminagashiMarble",
            build: 42,
            computed: vec![
                calc("urushi_lacquer", Calc::Surface(Surf::Urushi, 420_001), "the tray rim's lacquer"),
                calc("still_water_sheen", Calc::Surface(Surf::StillWater, 420_002), "greyscale height for the water's faint sheen normal; the marbling is the dash's area-preserving maps"),
                calc("washi_paper_fibre", Calc::Surface(Surf::Washi, 420_003), "labelled fibre texture under the labels"),
            ],
            deferred: vec!["the gear stone (200 px) and the side stones (260x130): pebble geometry is modelled with the layout"],
            ..Kit::default()
        },
        "t50_floodlit" => Kit {
            key: "T50Floodlit",
            build: 43,
            computed: vec![
                calc("leather_binnacle_black", Calc::Surface(Surf::Leather, 430_001), "the binnacle surround (leather(...).set(\"texture\")) for edges and reflections"),
            ],
            swatches: vec![
                disc("spun_aluminium_chapter", mat::spun(metal::ALUMINIUM), "the chapter ring's fine circular brushing"),
                tile("carbon_twill_pane_frame", mat::carbon(10.0), "frames of the two 300x220 panes"),
            ],
            sprites: vec![
                ring(
                    "dial_ring_480",
                    480.0,
                    12.0,
                    [
                        mat::polished(metal::ALUMINIUM).named("t50_chamfer"),
                        mat::polished(metal::ALUMINIUM).named("t50_top"),
                        mat::brushed(metal::GUNMETAL).named("t50_wall"),
                        mat::polished(metal::ALUMINIUM).named("t50_outer"),
                    ],
                    Some(mat::spun(metal::ALUMINIUM).named("t50_chapter")),
                    "the 480 px thin polished bezel over a satin spun chapter blank, no numerals (the scale follows the car's max rpm)",
                ),
                cap(
                    "centre_cap_200",
                    200.0,
                    26.0,
                    [mat::spun(metal::ALUMINIUM).named("t50_cap"), mat::polished(metal::ALUMINIUM).named("t50_cap_chamfer")],
                    "the 200 px spun-turned cap over the hub",
                ),
            ],
            notes: "The needle's floodlit shadow is the dash's projection maths; these are the hardware it falls on.",
            ..Kit::default()
        },
        "lfa_v10_nurburgring" => Kit {
            key: "LfaV10Nurburgring",
            build: 47,
            swatches: vec![disc("spun_titanium", mat::spun(metal::TITANIUM), "the ring's circular grain and its tangential anisotropy")],
            sprites: vec![ring(
                "titanium_ring_480",
                480.0,
                24.0,
                metal_set(metal::TITANIUM, mat::spun(metal::TITANIUM), "lfa"),
                None,
                "the floating 480 px titanium ring, 24 px wide (r_in 216), no face or pivot",
            )],
            ..Kit::default()
        },
        "hakosuka_s20" => Kit {
            key: "HakosukaS20",
            build: 48,
            textures: vec![
                tex(
                    "worn_steering_wood",
                    "macro photograph of worn varnished dark wood from a vintage steering wheel rim, fine straight grain, soft wear, flat top-down view, even diffuse light, seamless tileable texture",
                    "knots, cracks, stitching, text, objects, lighting falloff, perspective, seams, blur, cartoon",
                    480_002,
                    "wood in the environment the bright rings reflect",
                ),
            ],
            computed: vec![
                calc("crackle_black_paint", Calc::Surface(Surf::Crackle, 480_001), "bare black panel finish (the same seed in HakosukaS20 and ZNismoSport, so both get the same texture)"),
            ],
            sprites: {
                let chrome = || {
                    [
                        mat::polished(metal::CHROME).named("s20_chamfer"),
                        mat::polished(metal::CHROME).named("s20_top"),
                        mat::matte([0.01, 0.01, 0.01]).named("s20_wall"),
                        mat::polished(metal::CHROME).named("s20_outer"),
                    ]
                };
                let mut v = vec![
                    ring("tube_ring_420", 420.0, 8.0, chrome(), Some(mat::matte([0.006, 0.006, 0.006]).named("s20_tube")), "the two big dials: a thin bright chrome ring on a deep matte tube (8 px width proposed)"),
                    ring("small_dial_ring_150", 150.0, 5.0, chrome(), None, "the three 150 px small dials (5 px width proposed); render straight, the 12° turn is in the kit"),
                ];
                v.extend(jewel_pair("jewel_lamp_28_off", "jewel_lamp_28_on", 28.0, "the 10 lamps on 740x28: 28 px jewel lenses"));
                v
            },
            ..Kit::default()
        },
        "sim_pit_wall" => Kit {
            key: "SimPitWall",
            build: 49,
            computed: vec![
                calc("antiglare_matte_grain", Calc::Surface(Surf::Antiglare, 160_001), "labelled micro-grain over the screen face (luminance modulation of 4% at most); the pixel grid stays procedural"),
            ],
            swatches: vec![tile("carbon_twill_carrier", mat::carbon(10.0), "the LED carrier surface")],
            sprites: led_pair("shift_led_32_off", "shift_led_32_on", 32.0, "14 LEDs on 760x32: 32 px caps (the same design as SimInputTrace's)").to_vec(),
            ..Kit::default()
        },
        "kaleidoscope_mirror" => Kit {
            key: "KaleidoscopeMirror",
            build: 51,
            computed: vec![
                calc("chip_glass_inclusions", Calc::Surface(Surf::SeedGlass, 510_001), "labelled grain map inside the eight chips; the mirror copies are the dash's dihedral group"),
            ],
            sprites: vec![ring(
                "eyepiece_ring_380",
                380.0,
                10.0,
                [
                    mat::polished(metal::BLACK_CHROME).named("kal_chamfer"),
                    mat::knurled(metal::BLACK_CHROME, 4.0, false).named("kal_knurl"),
                    mat::brushed(metal::GUNMETAL).named("kal_wall"),
                    mat::knurled(metal::BLACK_CHROME, 4.0, false).named("kal_outer"),
                ],
                None,
                "the knurled black-chrome eyepiece ring round the 380 px figure (10 px width and 4 px knurl pitch proposed)",
            )],
            ..Kit::default()
        },
        "koenigsegg_gyro" => Kit {
            key: "KoenigseggGyro",
            build: 52,
            swatches: vec![
                tile("carbon_twill_12", mat::carbon(12.0), "the rotating ring band"),
                tile("brushed_titanium", mat::brushed(metal::TITANIUM), "the inner rim"),
            ],
            sprites: vec![ring(
                "instrument_ring_540",
                540.0,
                30.0,
                [
                    mat::polished(metal::TITANIUM).named("kgy_chamfer"),
                    mat::carbon(12.0).named("kgy_carbon"),
                    mat::brushed(metal::TITANIUM).named("kgy_wall"),
                    mat::polished(metal::TITANIUM).named("kgy_outer"),
                ],
                None,
                "the 540 px instrument ring: carbon band, brushed titanium rim, polished chamfers (30 px width proposed); the kit turns it with steering",
            )],
            ..Kit::default()
        },
        "aperture_nine" => Kit {
            key: "ApertureNine",
            build: 53,
            swatches: vec![tile(
                "brushed_black_titanium_blade",
                mat::brushed([0.05, 0.05, 0.055]).set("coat", 1.0).set("coat_rough", 0.2),
                "the iris blades' anisotropic lobe (18% luminance at most); the iris geometry is the dash's nine-disc maths",
            )],
            ..Kit::default()
        },
        "revuelto_corsa" => Kit {
            key: "RevueltoCorsa",
            build: 56,
            computed: vec![
                calc("forged_composite_large_chips", Calc::Surface(Surf::ForgedChips, 560_001), "the hexagon pod body"),
            ],
            deferred: vec![
                "the hex-mesh grille: the hero library has no hexagon perforation yet",
                "the 300 px hexagon pod: the library has no hexagon outline yet, and the anodise tint is not in the brief",
            ],
            ..Kit::default()
        },
        "z_nismo_sport" => Kit {
            key: "ZNismoSport",
            build: 57,
            computed: vec![
                calc("crackle_black_paint", Calc::Surface(Surf::Crackle, 480_001), "bare black panel finish (the same seed in HakosukaS20 and ZNismoSport, so both get the same texture)"),
                calc("dash_top_leatherette", Calc::Surface(Surf::Leatherette, 570_002), "the dash top the pods stand on (stitching is geometry)"),
            ],
            sprites: vec![
                ring(
                    "hooded_pod_170",
                    170.0,
                    12.0,
                    [
                        mat::polished(metal::CHROME).named("z_chamfer"),
                        mat::matte([0.012, 0.012, 0.012]).named("z_crackle").rough(0.7),
                        mat::matte([0.006, 0.006, 0.006]).named("z_wall"),
                        mat::matte([0.012, 0.012, 0.012]).named("z_outer").rough(0.7),
                    ],
                    Some(mat::matte([0.004, 0.004, 0.004]).named("z_tube")),
                    "the 170 px hooded pods: matte crackle-black tube with a polished inner ring (12 px width proposed); render straight, the turn is in the kit",
                ),
                Sprite {
                    name: "pod_crystal_170",
                    size: 180.0,
                    parts: vec![Part::crystal("crystal", [0.0, 0.0], 12.0, 79.0, 4.0, 2.0, mat::glass([1.0, 1.0, 1.0]))],
                    swing: true,
                    use_: "the 170 px pod crystal (reflections only, drawn over the needle)",
                },
            ],
            ..Kit::default()
        },
        "gt7_cockpit_pro" => Kit {
            key: "Gt7CockpitPro",
            build: 22,
            textures: vec![tex(
                "antiglare_micro_matrix",
                "macro photograph of an anti-glare matte black display coating over a fine regular micro-matrix of tiny square pixel cells, near black, uniform, flat top-down view, even diffuse light, seamless tileable texture",
                "text, numbers, glow, colour, moire bands, objects, lighting falloff, perspective, seams, blur, cartoon",
                220_001,
                "the arch's black-glass LED carrier (RESEARCH.md §8 library gap: the brief's fine matrix re-made at the cockpit scale), sampled into the Blender carrier",
            )],
            sprites: vec![Sprite {
                name: "arch_lens_9x30",
                size: 46.0,
                parts: vec![
                    Part::extrude(
                        "cell",
                        Outline::rrect(0.0, 0.0, 13.0, 34.0, 6.5, 6),
                        0.0,
                        2.0,
                        1.5,
                        mat::piano_black().named("arch_cell"),
                    ),
                    Part::extrude(
                        "lens",
                        Outline::rrect(0.0, 0.0, 9.0, 30.0, 4.5, 6),
                        2.0,
                        2.0,
                        2.0,
                        Mat::new("dielectric", "arch_smoked_lens")
                            .color([0.016, 0.016, 0.018])
                            .rough(0.05)
                            .set("coat", 1.0)
                            .set("coat_rough", 0.0),
                    ),
                ],
                swing: true,
                use_: "one unlit smoked LED lens of the arch (9x30 tick in a 13x34 black-glass cell, widened at board r6 so the gaps are about half a tick, Gt7HoodPro's lens material), rendered upright at the rest key and the two swing keys; the kit instances it radially on any arch radius (RESEARCH.md §8 library gap) and draws the lit LED over it",
            }],
            deferred: vec!["the arch carrier, feet, pod and slots as one plate (sized by the reviewed Penpot board)"],
            notes: "Shares Gt7HoodPro's materials; only the layout-independent arch lens and carrier texture are pre-built.",
            ..Kit::default()
        },
        "rack_focus" => Kit {
            key: "RackFocus",
            build: 58,
            textures: vec![tex(
                "obsidian_volcanic_glass",
                "macro photograph of polished black obsidian volcanic glass, faint conchoidal fracture ripples and subtle flow banding, near black, flat top-down view, even diffuse light, seamless tileable texture",
                "rock chunks, edges, colour, rainbow sheen, text, objects, lighting falloff, perspective, seams, blur, cartoon",
                580_001,
                "the slab face's macro relief, seen only in its 18/255 crescent and the 1 px rim (RESEARCH.md §8, library gap 1)",
            )],
            swatches: vec![tile(
                "polished_obsidian",
                Mat::new("dielectric", "obsidian")
                    .color([0.003, 0.003, 0.0035])
                    .rough(0.05)
                    .set("coat", 1.0)
                    .set("coat_rough", 0.02),
                "the slab's rim and crescent highlight at the rest key (RESEARCH.md §8, library gap 2); the G-swing azimuths are the kit's light",
            )],
            sprites: {
                let pod = |name: &'static str, glow: f32, mat_name: &str, swing: bool| Sprite {
                    name,
                    size: 76.0,
                    parts: vec![
                        Part::extrude(
                            "collar",
                            Outline::rrect(0.0, 0.0, 64.0, 40.0, 20.0, 8),
                            0.0,
                            2.0,
                            1.0,
                            mat::polished(metal::BLACK_CHROME).named("pod_collar"),
                        ),
                        Part::extrude(
                            "lens",
                            Outline::rrect(0.0, 0.0, 58.0, 34.0, 17.0, 8),
                            2.0,
                            6.0,
                            3.0,
                            mat::led_cap([1.0, 1.0, 1.0], glow).set("radius", 17.0).named(mat_name),
                        ),
                    ],
                    swing,
                    use_: "the 10 slim pods: a 58x34 lens in a 64x40 black-chrome collar (34 px lens height read from the brief, about 60 px wide to span 720 px; RESEARCH.md §11.4), tinted by the kit",
                };
                vec![
                    pod("slim_pod_34_off", 0.0, "pod_off", true),
                    pod("slim_pod_34_on", LED_ON_GLOW, "pod_on", false),
                ]
            },
            deferred: vec![
                "the slab outline, tile frames and focus-scale engraving (sized by the Penpot board)",
                "the eight-leaf iris bokeh kernels (CPU, the dash's own maths, RESEARCH.md §4)",
            ],
            notes: "Material realism only (the pure professional rule); the depth itself is the dash's defocus and parallax.",
            ..Kit::default()
        },
        "golden_angle" => Kit {
            key: "GoldenAngle",
            build: 60,
            computed: vec![
                calc("bead_inner_sparkle", Calc::Surface(Surf::Sparkle, 600_001), "labelled sparkle grain inside the bead; the seed spiral is the dash's Vogel model"),
            ],
            sprites: vec![cap(
                "seed_bead_26",
                26.0,
                9.0,
                [mat::jewel([0.6, 0.42, 0.16], 0.0, 13.0).named("bead_crystal"), mat::piano_black().named("bead_seat")],
                "the 26 px domed crystal bead; one sprite serves every seed",
            )],
            ..Kit::default()
        },
        "rattrapante_sector" => Kit {
            key: "RattrapanteSector",
            build: 61,
            swatches: vec![disc("spun_titanium_arc_rail", mat::spun(metal::TITANIUM), "the arc rail's tangential grain")],
            ..Kit::default()
        },
        // Liquid Glass asset orchestrator, 2026-12-01 (RESEARCH.md LIBRARY GAP): the etch's frost.
        "lumen_etch" => Kit {
            key: "LumenEtch",
            build: 62,
            textures: vec![tex(
                "cast_acrylic_laser_frost",
                "extreme macro photograph of laser engraved cast acrylic, dense white frosted micro fractures and tiny melted pits left by a CO2 laser raster, very fine faint horizontal raster lines, uniform frosted surface, monochrome white grain on dark grey, flat top-down view, even diffuse light, seamless tileable texture, material scan",
                "text, letters, numbers, logo, symbols, glyphs, shapes, objects, plastic sheet edge, bubbles, droplets, perspective, vignette, lighting falloff, seams, blur, colour, cartoon",
                620_001,
                "the etch's frost: sparkle and cut-line roughness inside the etched glyphs only, at 4% amplitude at most (the etch is the light source; the clear slab between the glyphs stays the kit's optical glass)",
            )],
            notes: "The light guide (TIR, guided flux, graded etch) is the dash's optics; this is only the frost grain of the engraving.",
            ..Kit::default()
        },
        "eva_bio_sync" => Kit {
            key: "EvaBioSync",
            build: 64,
            computed: vec![
                calc("cell_nucleus_grain", Calc::Surface(Surf::Chromatin, 640_001), "optional modulation of the lit-cell gradient"),
            ],
            ..Kit::default()
        },
        "mclaren_slim_display" => Kit {
            key: "MclarenSlimDisplay",
            build: 65,
            computed: vec![
                calc("antiglare_matte_grain", Calc::Surface(Surf::Antiglare, 160_001), "labelled micro-grain over the screen face (luminance modulation of 4% at most); the pixel grid stays procedural"),
                calc("alcantara_black", Calc::Surface(Surf::Alcantara, 650_002), "the dash top the slab folds into (alcantara(...).set(\"texture\"))"),
            ],
            ..Kit::default()
        },
        "bionic_spaceframe" => Kit {
            key: "BionicSpaceframe",
            build: 68,
            swatches: vec![tile("brushed_titanium_strut", mat::brushed(metal::TITANIUM), "the struts' surface (base 12% luminance at most); the truss is the dash's Michell geometry")],
            ..Kit::default()
        },
        // Liquid Glass asset orchestrator, 2026-12-01 (RESEARCH.md LIBRARY GAP): the faceplate grain.
        "fibre_optic_corona" => Kit {
            key: "FibreOpticCorona",
            build: 69,
            textures: vec![tex(
                "fused_faceplate_micro",
                "microscope photograph of a polished fused fibre optic faceplate cross section, thousands of tiny round glass fibre cores packed in a hexagonal honeycomb lattice, grouped in hexagonal multifibre blocks with thin dark boundaries, a few scattered black absorber fibres, monochrome grey, flat top-down view, even diffuse light, seamless tileable texture",
                "text, numbers, logo, cables, strands, bundle, perspective, vignette, lighting falloff, glare, seams, blur, colour, cartoon, circles of different sizes",
                690_001,
                "the fused-faceplate grain inside the 37 hexagonal cells, at 4% amplitude at most, so the plate reads as fused glass; the fibres and their light are the dash's optics",
            )],
            notes: "If the 1:1 vet finds the honeycomb irregular, this texture is rejected and a computed hex-block surface replaces it.",
            ..Kit::default()
        },
        "star_sail_origami" => Kit {
            key: "StarSailOrigami",
            build: 70,
            swatches: vec![tile("brushed_film_hairline", mat::brushed(metal::ALUMINIUM), "optional facet sheen (use its normal); the fold is the dash's Miura-ori maths")],
            ..Kit::default()
        },
        "hyperbolic_tiles" => Kit {
            key: "HyperbolicTiles",
            build: 72,
            computed: vec![
                calc("etched_glass_grain", Calc::Surface(Surf::EtchedGlass, 720_001), "labelled sparkle map on the two disc faces; the tiling is the dash's Poincaré maths"),
            ],
            sprites: vec![ring(
                "disc_rim_ring_400",
                400.0,
                8.0,
                metal_set(metal::ALUMINIUM, mat::machined_alu(), "hyp"),
                None,
                "the 400 px thin machined rim (8 px width proposed); one render, mirrored for both discs",
            )],
            ..Kit::default()
        },
        _ => return None,
    };
    Some(k)
}

#[cfg(test)]
mod tests {
    use super::*;

    const KPR9_BANNED: &[&str] = &[
        "gauge",
        "dial",
        "speedometer",
        "tachometer",
        "watch",
        "clock",
        "dashboard",
        "numeral",
        "tick",
    ];

    #[test]
    fn all_sdxl_prompts_pass_kpr9_banned_word_guard() {
        for snake in ORDER {
            let k = kit(snake).unwrap_or_default();
            for t in &k.textures {
                let lower = t.recipe.prompt.to_ascii_lowercase();
                for &word in KPR9_BANNED {
                    assert!(
                        !lower.contains(word),
                        "KPR9 violation in {snake}::{}: prompt contains banned word `{word}`: {:?}",
                        t.recipe.name,
                        t.recipe.prompt
                    );
                }
            }
        }
    }

    #[test]
    fn batch_a_scope_invariants_hold() {
        assert!(!ORDER.contains(&"drift_glass"));
        assert!(!ORDER.contains(&"windshield_hud"));
        assert!(!ORDER.contains(&"amg_mbux_track_pace"));

        let cymatic = kit("cymatic_resonance_field").expect("cymatic");
        assert!(cymatic.notes.contains("assets/glass/blue_noise_128.png"));

        let gtr = kit("gtr_nismo_mfd").expect("gtr");
        let ring = gtr
            .sprites
            .iter()
            .find(|s| s.name == "tach_ring_460")
            .expect("tach_ring_460");
        assert_eq!(
            ring.parts[0].to_json()["profile"].as_array().map(|p| !p.is_empty()),
            Some(true)
        );
        assert!(ring.use_.contains("26 px"));
    }
}
