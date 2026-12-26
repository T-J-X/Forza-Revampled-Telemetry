//! Golden-image tests, one test per catalog cluster (named after its module, so
//! `cargo test -p fh6-clusters <snake_name>` runs exactly that cluster).
//!
//! Each cluster is settled on the four review states (`fh6_clusters::review::STATES`) in every view
//! it is designed for (cockpit, and hood when the catalog says so), rendered on the GPU at
//! 1920x1080, cropped to the view envelope and compared perceptually with
//! `tests/golden/images/<Theme>[_hood]_<state>.png`. A dash with a race page
//! (`review::RACE_PAGE`) is also settled on the same states in a race (`review::RACE_STATES`),
//! compared with `<Theme>[_hood]_race_<state>.png`. A dash in [`UNFRAMED`] is drawn once more without
//! its outside frame, in cruise, and compared with `<Theme>[_hood]_unframed_02_mid_cruise.png`.
//!
//! The goldens are lavapipe's (Mesa's software Vulkan driver), on GitHub or in WSL on the PC, and
//! only with it are they compared or written (`docs/goldens.md`; TJX, 2026-11-29: "Cloud lavapipe
//! only", and 2026-11-30: "WSL lavapipe here"). On any other adapter (the
//! PC's card, WARP) each cluster is still rendered, so a wgpu error or a panic fails, but nothing is
//! compared unless `FH6_GOLDEN_STRICT=1`, and `FH6_UPDATE_GOLDEN` fails there rather than overwrite
//! a lavapipe golden with a card render (`support::GoldenMode`).
//!
//! Run with `FH6_UPDATE_GOLDEN=1` on lavapipe to (re)write the goldens after an intended visual
//! change; review the new PNGs before committing them. A cluster chat only ever rewrites its own
//! goldens.
#![cfg(not(target_arch = "wasm32"))]
#![allow(
    clippy::expect_used,
    reason = "test: a cluster missing from the registry or catalog should stop the test with its name"
)]

mod support;

use fh6_clusters::{
    catalog, registry,
    review::{RACE_PAGE, STATES},
};
use fh6_core::ClusterTheme;
use fh6_kit::View;

/// The dashes whose outside frame the driver can take away (`fh6_clusters::housing`) and whose picture
/// without it is a golden too. In the order of their names.
const UNFRAMED: [ClusterTheme; 1] = [ClusterTheme::KoenigseggGyro];

/// Renders every view and state of `theme` and compares them with the goldens.
fn check(theme: ClusterTheme) {
    let entry = registry::entry(theme).expect("registered");
    let views = catalog::entry(theme).expect("in the catalog").views;
    let mut failures = Vec::new();
    let mut gpu = support::gpu();
    let mode = support::golden_mode(gpu.ctx.adapter_summary());
    // All dashes share one kit, and no dash may show in the pictures of another.
    gpu.forget_earlier_drawings();
    for (view, suffix) in [(View::Cockpit, ""), (View::Hood, "_hood")] {
        let wanted = match view {
            View::Hood => views.hood,
            _ => views.cockpit || views.raised_hud,
        };
        if !wanted {
            continue;
        }
        for state in &STATES {
            let img = gpu.render_cluster(entry, view, state);
            let name = format!("{theme}{suffix}_{}", state.name);
            if let Some(f) = support::check_golden(&name, &img, mode) {
                failures.push(f);
            }
        }
        if UNFRAMED.contains(&theme) {
            let state = &STATES[1];
            let img = gpu.render_cluster_unframed(entry, view, state);
            let name = format!("{theme}{suffix}_unframed_{}", state.name);
            if let Some(f) = support::check_golden(&name, &img, mode) {
                failures.push(f);
            }
        }
        if RACE_PAGE.contains(&theme) {
            for (i, state) in STATES.iter().enumerate() {
                let img = gpu.render_cluster_race(entry, view, i);
                let name = format!("{theme}{suffix}_race_{}", state.name);
                if let Some(f) = support::check_golden(&name, &img, mode) {
                    failures.push(f);
                }
            }
        }
    }
    assert!(failures.is_empty(), "golden mismatches:\n{}", failures.join("\n"));
}

macro_rules! goldens {
    ($($name:ident => $theme:ident),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                check(ClusterTheme::$theme);
            }
        )*

        #[test]
        fn every_catalog_cluster_has_a_golden_test() {
            let listed = [$(ClusterTheme::$theme),*];
            for e in &catalog::CATALOG {
                assert!(listed.contains(&e.theme), "{} has no golden test", e.theme);
            }
            let names = [$(stringify!($name)),*];
            for (n, t) in names.iter().zip(listed.iter()) {
                assert_eq!(catalog::entry(*t).map(|e| e.snake), Some(*n));
            }
        }
    };
}

goldens! {
    liquid_glass => LiquidGlass,
    vision_spatial_glass => VisionSpatialGlass,
    gt7_hood_pro => Gt7HoodPro,
    amg_mbux_superscreen => AmgMbuxSuperscreen,
    drift_glass => DriftGlass,
    glyph_dot_matrix => GlyphDotMatrix,
    porsche_analog => PorscheAnalog,
    pagani_horologerie => PaganiHorologerie,
    bugatti_tourbillon => BugattiTourbillon,
    lfa_v10_nurburgring => LfaV10Nurburgring,
    koenigsegg_gyro => KoenigseggGyro,
    bosch_ddu => BoschDdu,
    valkyrie_lmp1 => ValkyrieLmp1,
    gt7_modular_tripod => Gt7ModularTripod,
    tesla_adas => TeslaAdas,
    windshield_hud => WindshieldHud,
    ar_nav_wayfinder => ArNavWayfinder,
    f35_helmet_hmd => F35HelmetHmd,
    retro_cyber => RetroCyber,
    synthwave_outrun => SynthwaveOutrun,
    eva_bio_sync => EvaBioSync,
    chrono_event_horizon => ChronoEventHorizon,
    neural_cyber_synapse => NeuralCyberSynapse,
    solaris_warp_core => SolarisWarpCore,
    aero_plasma_blade => AeroPlasmaBlade,
    shibuya_chromatic_prisma => ShibuyaChromaticPrisma,
    kinetic_liquid_metal => KineticLiquidMetal,
    cymatic_resonance_field => CymaticResonanceField,
    chrono_multiverse => ChronoMultiverse,
    lumen_etch => LumenEtch,
    vernier_loupe => VernierLoupe,
    dichroic_louvre => DichroicLouvre,
    fibre_optic_corona => FibreOpticCorona,
    aperture_nine => ApertureNine,
    aero_smoke_tunnel => AeroSmokeTunnel,
    rattrapante_sector => RattrapanteSector,
    sapphire_mystery => SapphireMystery,
    rack_focus => RackFocus,
    bionic_spaceframe => BionicSpaceframe,
    geodesic_well => GeodesicWell,
    lightpainter => Lightpainter,
    tread_seismograph => TreadSeismograph,
    star_sail_origami => StarSailOrigami,
    arc_ladder_cascade => ArcLadderCascade,
    aurora_veil => AuroraVeil,
    isochromatic_load_path => IsochromaticLoadPath,
    abyssal_shear_bloom => AbyssalShearBloom,
    harmonograph_drive => HarmonographDrive,
    amg_mbux_supersport => AmgMbuxSupersport,
    skyline_r34_mfd => SkylineR34Mfd,
    vision_petals => VisionPetals,
    amg_one_f1 => AmgOneF1,
    carplay_island => CarplayIsland,
    gt3_rs_apogee => Gt3RsApogee,
    gt7_cockpit_pro => Gt7CockpitPro,
    liquid_morph => LiquidMorph,
    amg_mbux_track_pace => AmgMbuxTrackPace,
    gtr_nismo_mfd => GtrNismoMfd,
    sim_input_trace => SimInputTrace,
    lorenz_butterfly => LorenzButterfly,
    amg_mbux_classic => AmgMbuxClassic,
    suminagashi_marble => SuminagashiMarble,
    t50_floodlit => T50Floodlit,
    hakosuka_s20 => HakosukaS20,
    sim_pit_wall => SimPitWall,
    kaleidoscope_mirror => KaleidoscopeMirror,
    revuelto_corsa => RevueltoCorsa,
    z_nismo_sport => ZNismoSport,
    golden_angle => GoldenAngle,
    mclaren_slim_display => MclarenSlimDisplay,
    hopf_fibration => HopfFibration,
    hyperbolic_tiles => HyperbolicTiles,
    faraday_mandala => FaradayMandala,
    twin_dial_charm => TwinDialCharm,
}

/// Only lavapipe on Vulkan is the reference: not the card, not WARP, not llvmpipe through GL.
#[test]
fn only_lavapipe_is_the_golden_reference() {
    let adapter = |name: &str, backend: &str, device_type: &str, driver: &str| fh6_gpu::AdapterSummary {
        name: name.into(),
        backend: backend.into(),
        device_type: device_type.into(),
        driver: driver.into(),
    };
    let lavapipe = adapter(
        "llvmpipe (LLVM 19.1.1, 256 bits)",
        "Vulkan",
        "Cpu",
        "llvmpipe Mesa 25.0.7",
    );
    assert!(support::is_reference_adapter(&lavapipe));
    let card = adapter("NVIDIA GeForce RTX 3070 Ti Laptop GPU", "Dx12", "DiscreteGpu", "");
    assert!(!support::is_reference_adapter(&card));
    let warp = adapter("Microsoft Basic Render Driver", "Dx12", "Cpu", "");
    assert!(!support::is_reference_adapter(&warp));
    let gl = adapter("llvmpipe (LLVM 19.1.1, 256 bits)", "Gl", "Cpu", "");
    assert!(!support::is_reference_adapter(&gl));
}
