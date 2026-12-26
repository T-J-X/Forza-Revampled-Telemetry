//! Draws the OSD with the render kit: the dimmed backdrop, the live-zone header, the focus echo
//! (lifted over the rendered driving position on the camera rows, see [`crate::drive`]), and
//! the Liquid Glass control panel (tabs, rows, carousel thumbnails, keyboard and remap cards,
//! hint bar). Authored in 4K units (3840×2160, scaled by `height / 2160`); the panel stays
//! right-aligned on wider screens. Allocation-free.
use crate::anim::{AnimTargets, OsdAnim};
use crate::drive::{self, DriveImages};
use crate::fit::CockpitFit;
use crate::keyboard::{self, Key};
use crate::model::{self, Ctx, Line, RowId, RowKind, RowList, Tab, MAX_ROWS};
use crate::nav::{Mode, OsdController};
use crate::remap;
use crate::revs;
use fh6_clusters::clusters::liquid_glass;
use fh6_core::{AppConfig, ClusterTheme, ScrimFit};
use fh6_kit::optics::absorption_coefficient;
use fh6_kit::scrim::{self, Wash};
use fh6_kit::{
    vec2, Affine, Align, Awaited, BlendMode, Cap, Cluster, Color, FontId, FontRole, Fonts, Glow, Gradient, ImageId,
    Kit, LayerOptions, Layout, OpticalGlass, Painter, Palette, Piece, Pool, Pools, Rect, Shape, Stroke, TextStyle,
    VAlign, Vec2, View,
};
use std::fmt::Write as _;
use std::time::Duration;

/// Reference size the OSD is authored in.
pub const REF_H: f32 = 2160.0;
/// Panel bounds (4K, before the right-align offset). The column is 1340 wide so ten-foot type
/// fits it (orch-osd board OSD+1+3, round 2b).
pub const PANEL: Rect = Rect {
    min: vec2(2220.0, 140.0),
    max: vec2(3700.0, 2020.0),
};
/// The live zone's right edge (4K units): the live cluster stays centred where it was before the
/// column widened, so widening the column does not move the cluster being judged.
const LIVE_ZONE_RIGHT: f32 = 2380.0;
const PANEL_R: f32 = 56.0;
const CX0: f32 = 2300.0;
const CX1: f32 = 3640.0;
/// The one left text edge in the panel.
const TX: f32 = CX0 + 28.0;
/// The one right edge of every value, slider track and toggle.
const VX: f32 = CX1 - 68.0;
const TABS_Y: f32 = 276.0;
const ROWS_Y0: f32 = 424.0;
const ROWS_Y1: f32 = 1736.0;
const HINT_Y: f32 = 1846.0;
/// Ten-foot type (ISO 15008 at 2.2 m on a 55" 4K screen, 1 px = 0.317 mm): no text under a
/// 34 px cap (16 arcmin), rows and values at 42 (20 arcmin), the focused row's label and value at
/// 46, so focus also reads by size.
const LABEL_CAP: f32 = 42.0;
const VALUE_CAP: f32 = 42.0;
const FOCUS_CAP: f32 = 46.0;
const HELP_CAP: f32 = 34.0;
const SECTION_CAP: f32 = 34.0;
/// What a section heading adds above its row: it stands nearer to that row than to the one before.
const SECTION_GAP: f32 = 108.0;
/// Clear space above and below the focused row, outside its platter. A rounded edge mirrors
/// what lies within about 35 px of it (`docs/specs/optics.md` §7), so with every row's own
/// padding nothing comes within 64 px of the platter: no row and no section heading shows as a
/// ghost in its rim.
const FOCUS_GAP: f32 = 56.0;
const TAB_CAP: f32 = 34.0;
/// Smallest tab cap when the labels have to shrink to fit: the ten-foot floor. Below it the
/// gaps between the tabs shrink instead.
const TAB_MIN_CAP: f32 = 34.0;
/// Hint and status text.
const HINT_CAP: f32 = 34.0;
/// Black pool behind the focus echo.
const ECHO_SCRIM: f32 = 0.45;
/// How far the focus echo rises on the camera rows (4K units), clearing the way for the
/// driving position under it.
const ECHO_LIFT: f32 = 300.0;
/// The driving position's top edge (4K units); it is centred on the live zone.
const DRIVE_TOP: f32 = 850.0;
/// The black pool under the driving position (radii, 4K units): the renders are black
/// upholstery and carbon, and read as a product shot on black.
const DRIVE_POOL: Vec2 = vec2(620.0, 390.0);
/// Clear space between the driving position and the live cluster's envelope (4K units), and the
/// smallest scale the view is drawn at before it fades out instead.
const DRIVE_CLEAR: f32 = 64.0;
const DRIVE_MIN_SCALE: f32 = 0.6;
/// The seat height the game's camera files ship with (mm, `AppConfig::default`), where the
/// default eye's ring sits.
const DEFAULT_SEAT_MM: f32 = -45.0;
/// Black pool behind the live cluster.
const LIVE_SCRIM: f32 = 0.35;
/// The envelope a thumbnail is fitted to, as in the tokens' `layout` (4K px, local to the
/// anchor, x y w h): the cockpit's, or the hood's for a dash made for the hood alone
/// ([`thumb_envelope`]).
const COCKPIT_ENVELOPE: [f32; 4] = [-720.0, -320.0, 1440.0, 560.0];
const HOOD_ENVELOPE: [f32; 4] = [-880.0, -220.0, 1760.0, 400.0];
/// The share of a card the envelope fills, so a dash drawn to its envelope's edge (Bonnet Line)
/// keeps clear of the card's rim.
const THUMB_FILL: f32 = 0.96;

/// Screen geometry for a target size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    /// Target pixels per 4K unit.
    pub k: f32,
    /// Extra width (4K units) on screens wider than 16:9; the panel shifts right by it.
    pub ox: f32,
    /// Target size.
    pub size: (u32, u32),
}

impl Frame {
    /// The frame for `size`.
    #[must_use]
    pub fn new(size: (u32, u32)) -> Self {
        let k = size.1.max(1) as f32 / REF_H;
        let ox = (size.0.max(1) as f32 / k - 3840.0).max(0.0);
        Self { k, ox, size }
    }

    /// Centre of the live zone (left of the panel), 4K units.
    #[must_use]
    pub fn live_centre_x(&self) -> f32 {
        (LIVE_ZONE_RIGHT + self.ox) * 0.5
    }
}

/// Where the live cluster's data comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LiveStatus {
    /// The game is paused or not sending: the live dyno drives the cluster.
    #[default]
    Dyno,
    /// Racing telemetry is flowing.
    Telemetry,
}

/// One carousel cell.
#[derive(Clone, Copy)]
pub struct Thumb<'a> {
    /// The cluster's theme.
    pub theme: ClusterTheme,
    /// The cluster, already updated this frame.
    pub cluster: &'a dyn Cluster,
}

/// Everything the OSD draw reads.
#[derive(Clone, Copy)]
pub struct DrawInput<'a> {
    /// The live cluster's engine speed (rpm): the rev map's fill.
    pub live_rpm: f32,
    /// Navigation state.
    pub ctl: &'a OsdController,
    /// The working config.
    pub cfg: &'a AppConfig,
    /// The cockpit-fit backend.
    pub fit: &'a dyn CockpitFit,
    /// Motion.
    pub anim: &'a OsdAnim,
    /// Screen geometry.
    pub frame: Frame,
    /// Monotonic time (notices, capture progress).
    pub now: Duration,
    /// The live cluster's display name.
    pub live_name: &'static str,
    /// Where the live data comes from.
    pub status: LiveStatus,
    /// The Cluster card's live thumbnails, in order −1, 0, +1 around the selected cluster (empty
    /// unless the Cluster row has focus).
    pub thumbs: &'a [Option<Thumb<'a>>; 3],
    /// The studio environment the glass mirrors (the Liquid Glass cluster's,
    /// [`liquid_glass::load_studio`]); `None` mirrors the kit's analytic studio.
    pub env: Option<ImageId>,
    /// The driving position's rendered layers (see [`drive::load`]); `None` draws its line
    /// drawing.
    pub drive: Option<DriveImages>,
    /// The live cluster's layout this frame ([`live_layout`]): the driving position keeps clear
    /// of it ([`drive_fit`]).
    pub live: Layout,
    /// The accent of last resort, when neither the palette's accent nor its primary can light
    /// the glass ([`osd_accent`]): the Liquid Glass family's primary from the tokens.
    pub fallback_accent: Color,
    /// Where the live cluster sits at height offset 0 (4K units down the screen): the
    /// default-height marker's place.
    pub default_y: f32,
    /// The OSD's OLED idle dim ([`crate::OsdHost::idle_dim`]): 1 in use, down to the dimmer's
    /// floor after three idle minutes. It turns down the light of the whole frame drawn so far,
    /// the live cluster included.
    pub idle_dim: f32,
}

/// A row's place in the scrolling content (relative to its top).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RowGeom {
    /// Top of the row.
    pub top: f32,
    /// Height.
    pub h: f32,
    /// A section heading sits above the row.
    pub section: bool,
    /// Clear space kept above (and below) the row: [`FOCUS_GAP`] when it has focus.
    pub gap: f32,
}

/// A row's height; a focused row with a help line grows so the 34 px help, descenders
/// included, stays 36 px inside the focus rim (under the level face, off the rounded edge). The
/// focused Cluster row is its card; unfocused it is a one-line row. The face buttons' row always
/// holds its second line.
fn row_height(row: RowId, kind: RowKind, focused: bool, help_shown: bool) -> f32 {
    if row == RowId::FaceButtons {
        return FACE_ROW_H;
    }
    match (kind, focused, help_shown) {
        (RowKind::Carousel, true, _) => CARD_H,
        (RowKind::Slider(_), _, false) => 196.0,
        (RowKind::Slider(_), _, true) => 292.0,
        (RowKind::Info, _, false) => 148.0,
        (_, _, false) => 140.0,
        (_, _, true) => 204.0,
    }
}

/// Where a row's content sits below its top: the label's cap middle, the slider track (or the
/// face buttons' line), and the help line. Each kind's content is centred in its row, so on the
/// focused platter it sits as far from the top rim as from the bottom one. The Cluster card
/// places its own parts ([`cluster_card`]).
#[derive(Debug, Clone, Copy, PartialEq)]
struct RowPlace {
    label: f32,
    track: f32,
    help: f32,
}

fn row_place(row: RowId, kind: RowKind, focused: bool, help_shown: bool) -> RowPlace {
    if row == RowId::FaceButtons {
        return RowPlace {
            label: FACE_LABEL_Y,
            track: FACE_LINE_Y,
            help: 0.0,
        };
    }
    let (label, track, help) = match (kind, focused, help_shown) {
        (RowKind::Carousel, true, _) => (CARD_HEAD_Y, 0.0, 0.0),
        (RowKind::Slider(_), _, false) => (64.0, 140.0, 0.0),
        (RowKind::Slider(_), _, true) => (66.0, 144.0, 228.0),
        (RowKind::Info, _, false) => (74.0, 0.0, 0.0),
        (_, _, false) => (70.0, 0.0, 0.0),
        (_, _, true) => (66.0, 0.0, 136.0),
    };
    RowPlace { label, track, help }
}

/// The layout of `rows` (row `focus` focused) and the content height. The focused row keeps
/// [`FOCUS_GAP`] clear above and below its platter; a section heading sits above that space.
#[must_use]
pub fn geometry(rows: &RowList, ctx: Ctx<'_>, focus: usize) -> ([RowGeom; MAX_ROWS], f32) {
    let mut out = [RowGeom::default(); MAX_ROWS];
    let mut help = Line::new();
    // The content starts below the viewport's fade, so nothing is faded before it scrolls.
    let mut y = EDGE_FADE;
    for (i, row) in rows.as_slice().iter().enumerate() {
        let section = model::section(*row).is_some();
        if section {
            y += SECTION_GAP;
        }
        let focused = i == focus;
        let gap = if focused { FOCUS_GAP } else { 0.0 };
        y += gap;
        let help_shown = focused && model::help_line(*row, ctx, &mut help);
        let h = row_height(*row, model::kind(*row, ctx), focused, help_shown);
        out[i] = RowGeom {
            top: y,
            h,
            section,
            gap,
        };
        y += h + gap;
    }
    (out, y)
}

/// Where the rows scroll to with row `fi` focused: the focused row near the middle, moved to
/// the nearest place where a whole row (with its section heading) starts at the top of the
/// viewport, so the list never opens on a row whose heading has scrolled away, and the end
/// padded by [`EDGE_FADE`] so the last row is never faded while it is all in view.
fn scroll_target(geo: &[RowGeom], fi: usize, total: f32) -> f32 {
    let visible = ROWS_Y1 - ROWS_Y0;
    let max_scroll = (total - visible + EDGE_FADE).max(0.0);
    let Some(g) = geo.get(fi) else { return 0.0 };
    let ideal = (g.top + g.h * 0.5 - visible * 0.5).clamp(0.0, max_scroll);
    // The focused row, with its clear space, stays clear of both fades.
    let lo = g.top + g.h + g.gap + EDGE_FADE - visible;
    let hi = g.top - g.gap - if g.section { SECTION_GAP } else { 0.0 } - EDGE_FADE;
    let fits = |s: f32| s >= lo - 0.5 && s <= hi + 0.5;
    let mut best = ideal;
    let mut best_d = f32::INFINITY;
    let starts = geo
        .iter()
        .map(|r| r.top - r.gap - if r.section { SECTION_GAP } else { 0.0 } - EDGE_FADE);
    for s in starts.chain([max_scroll]) {
        let s = s.clamp(0.0, max_scroll);
        let d = (s - ideal).abs();
        if fits(s) && d < best_d {
            best = s;
            best_d = d;
        }
    }
    best
}

/// How many tabs there are.
const TABS: usize = Tab::ALL.len();

/// Tab label centres and widths, and the cap they are set at.
#[must_use]
pub fn tab_slots(fonts: &Fonts) -> ([f32; TABS], [f32; TABS], f32) {
    let font = fonts.role(FontRole::Text);
    let gaps = (TABS - 1) as f32;
    let mut widths = [0.0f32; TABS];
    let mut cap = TAB_CAP;
    for _ in 0..3 {
        let style = TextStyle::new(font, cap);
        for (i, tab) in Tab::ALL.into_iter().enumerate() {
            widths[i] = fonts.measure(tab.label(), &style).width;
        }
        let total: f32 = widths.iter().sum();
        let avail = (CX1 - 28.0) - TX - gaps * 28.0;
        if total <= avail || total <= 0.0 {
            break;
        }
        cap = (cap * avail / total).max(TAB_MIN_CAP);
    }
    let total: f32 = widths.iter().sum();
    let gap = (((CX1 - 28.0) - TX - total) / gaps).max(0.0);
    let mut centres = [0.0f32; TABS];
    let mut x = TX;
    for i in 0..TABS {
        centres[i] = x + widths[i] * 0.5;
        x += widths[i] + gap;
    }
    (centres, widths, cap)
}

/// Where the animations should head for the current state.
#[must_use]
pub fn targets(ctl: &OsdController, cfg: &AppConfig, fit: &dyn CockpitFit, fonts: &Fonts, frame: Frame) -> AnimTargets {
    let rows = model::rows(ctl.tab(), ctl.ctx(cfg, fit));
    let fi = ctl.focus_index(&rows);
    let (geo, total) = geometry(&rows, ctl.ctx(cfg, fit), fi);
    let g = geo[fi];
    let scroll = scroll_target(&geo[..rows.len()], fi, total);
    let (centres, widths, _) = tab_slots(fonts);
    let ti = ctl.tab().index();
    let half = widths[ti] * 0.5 + TAB_FILL_PAD;
    let key = key_rect(ctl);
    let camera = ctl.mode() == Mode::Browse && rows.get(fi).is_some_and(model::is_camera_row);
    AnimTargets {
        glide: frame.live_centre_x(),
        focus_top: g.top,
        focus_bot: g.top + g.h,
        tab_left: centres[ti] - half,
        tab_right: centres[ti] + half,
        key: [key.min.x, key.min.y, key.max.x, key.max.y],
        scroll,
        echo_lift: if camera { 1.0 } else { 0.0 },
        calm: cfg.limiter_style.reduced_flash(),
        // The host adds the live cluster's revs ([`crate::OsdHost::update`]).
        rev: 0.0,
        at_shift: false,
    }
}

#[derive(Clone, Copy)]
struct Ink {
    pal: Palette,
    /// OSD accent (fills, rings): the palette accent unless it sits near the warning red.
    acc: Color,
    /// The same accent lifted for text.
    acc_text: Color,
    /// The accent as the light inside the glass (the inner light and the selected tab's fill):
    /// never so grey that the field reads as a slate or navy box.
    field: Color,
    text: FontId,
    /// The text family at [`STRONG_WEIGHT`] (the focused row's help line, the tags, the keycap letters), or the
    /// text face.
    strong: FontId,
    display: FontId,
}

/// The weight of [`Ink::strong`] (Titillium Web SemiBold, as on the board).
const STRONG_WEIGHT: u16 = 600;

impl Ink {
    fn ink(&self) -> Color {
        self.pal.roles.ink
    }
    fn muted(&self) -> Color {
        self.pal.roles.ink_muted
    }
    fn ghost(&self) -> Color {
        self.pal.roles.ink_ghost
    }
    fn hair(&self) -> Color {
        self.pal.roles.hairline
    }
    /// What is not in focus but still carries a value: unfocused slider fills and chevrons
    /// (about sRGB 110 on black, 4:1).
    fn quiet(&self) -> Color {
        self.pal.roles.ink.with_alpha(QUIET_INK)
    }
    fn accent(&self) -> Color {
        self.acc_text
    }
    /// Labels and instructions: 95% ink (over 4.5:1 at the 2.2 m blur gate, even over the dimmed
    /// game's brightest).
    fn label(&self) -> Color {
        self.pal.roles.ink.with_alpha(LABEL_INK)
    }
    /// A tag over a card (a neighbour's category): 82% ink in SemiBold, a step under the names
    /// and still over 4.5:1 at the blur gate on a short word ("Sci-Fi"; the muted ink measured
    /// 4.0:1 there).
    fn tag(&self) -> Color {
        self.pal.roles.ink.with_alpha(TAG_INK)
    }
    fn style(&self, font: FontId, cap: f32, paint: Color, align: Align) -> TextStyle {
        TextStyle::new(font, cap).paint(paint).align(align, VAlign::CapMiddle)
    }
    fn section(&self) -> TextStyle {
        TextStyle::new(self.text, SECTION_CAP)
            .paint(self.label())
            .align(Align::Left, VAlign::CapMiddle)
    }
    /// The small label over the focus echo: the heading's size in label ink, because it sits
    /// over the game's brightest part (the sky) rather than the column's dark pool.
    fn echo_label(&self) -> TextStyle {
        self.section().paint(self.label())
    }
}

/// The quiet ink's share of full ink, the label ink's and the tag ink's.
const QUIET_INK: f32 = 0.21;
const LABEL_INK: f32 = 0.95;
const TAG_INK: f32 = 0.82;
/// A dark mark on a lit accent (a switch's knob, the focused key's letter, a thumb's ring): the
/// palette's OLED black.
fn on_accent(ink: &Ink) -> Color {
    ink.pal.roles.oled_black
}

/// The share of a light under the glass that reaches the screen: a fill measures about two
/// thirds of its alpha through the platter and the bar.
const UNDER_GLASS: f32 = 0.67;

/// The alpha at which `field` under the glass shows at relative luminance `target` over black,
/// within `lo..=hi`: a dark accent gets more and a light one less, so the selected tab and the
/// focus light keep their contrast whatever the palette.
fn lit_alpha(field: Color, target: f32, lo: f32, hi: f32) -> f32 {
    (target / (UNDER_GLASS * field.luminance().max(1e-3))).clamp(lo, hi)
}

/// How dark the game is dimmed behind the OSD. The Phase 3 direction pairs about 45% black with
/// a σ 22 blur; the overlay cannot blur a game it does not capture, so it dims harder instead.
pub const DIM: f32 = 0.62;

/// The black underlay alpha that dims the game behind the OSD at `open` progress. Hosts pass
/// it to `Kit::set_underlay`, which applies it in the resolve: a full-screen shape would cost
/// about 0.9 ms of 4K blending, the underlay nothing measurable.
#[must_use]
pub fn underlay(open: f32) -> f32 {
    DIM * open.clamp(0.0, 1.0)
}

/// [`underlay`] with the OSD's idle dim (an opacity-scale value, 1 = not dimmed). The underlay is
/// composited over the game on encoded values, so the dim scales the game's share as it is and
/// the whole screen dims as one with the menu (which turns its light down by `dim_light`).
/// Outside 0..1 nothing is dimmed.
#[must_use]
pub fn underlay_dimmed(open: f32, idle_dim: f32) -> f32 {
    let through = 1.0 - underlay(open);
    let dim = if (0.0..1.0).contains(&idle_dim) { idle_dim } else { 1.0 };
    1.0 - through * dim
}

/// The share of light an opacity-scale dim leaves: an opacity scales the encoded value on screen
/// (ADR 0001), so the same step in light is its sRGB decode. Outside 0..1 nothing is dimmed.
fn dim_light(dim: f32) -> f32 {
    if (0.0..1.0).contains(&dim) {
        fh6_kit::color::srgb_to_linear(dim)
    } else {
        1.0
    }
}

/// The soft black pools under the OSD, in target pixels: behind the live cluster, the focus
/// echo, the driving position and the control column. They keep the menu dark over a bright game
/// frame and are invisible on OLED black. `blocker` is the real dash blocker while it stands
/// under the live cluster ([`live_backing`]): it is the backing then, and its soft shadow style is a
/// black pool of its own. The driving position's pool shrinks with it above a raised cluster
/// ([`drive_fit`]).
///
/// The host passes them to `Kit::set_pools` every frame, as it passes [`underlay`] to
/// `Kit::set_underlay`. Painted as shapes they cost about 0.4 ms of GPU time in a 4K frame (a
/// soft shape blends into two HDR targets for every pixel it covers); the kit writes them in a
/// pass that blends nothing.
#[must_use]
pub fn pools(anim: &OsdAnim, frame: Frame, layout: &Layout, cfg: &AppConfig, blocker: Option<&ScrimFit>) -> Pools {
    let open = anim.open.progress().clamp(0.0, 1.0);
    // The live-zone overlays and the panel fade in on this ease ([`ui`]), and their pools with
    // them.
    let eased = 1.0 - (1.0 - open) * (1.0 - open);
    let k = frame.k;
    let mut pools = Pools::NONE;
    if let Some(black) = blocker.and_then(|fit| scrim::soft_plate(fit, layout)) {
        pools.push(black);
    }
    if blocker.is_none() {
        // Behind the live cluster, so the game's own lit gauges do not compete with it.
        let s = layout.scale;
        pools.push(Pool::Ellipse {
            center: layout.to_target(vec2(0.0, -10.0)),
            radii: vec2(820.0 * s, 400.0 * s),
            alpha: LIVE_SCRIM * open,
        });
    }
    // Behind the echo, so 110 px type holds over a bright sky. It rises with the echo, and a
    // second one comes up under the driving position.
    let cx = frame.live_centre_x();
    let lift = anim.echo_lift.value();
    pools.push(Pool::Ellipse {
        center: vec2(cx, 880.0 - ECHO_LIFT * lift) * k,
        radii: vec2(700.0, 330.0) * k,
        alpha: ECHO_SCRIM * eased,
    });
    let (scale, fade) = drive_fit(layout, frame, seat_mm(cfg));
    let shown = lift.clamp(0.0, 1.0) * fade;
    if shown > 0.001 {
        pools.push(Pool::Ellipse {
            center: vec2(cx, DRIVE_TOP + drive::VIEW.y * 0.5 * scale) * k,
            radii: DRIVE_POOL * scale * k,
            alpha: ECHO_SCRIM * shown * eased,
        });
    }
    // Behind the control column, which has no panel. It slides in with the column.
    let slide = vec2(frame.ox + (1.0 - eased) * PANEL_SLIDE, 0.0);
    pools.push(Pool::RoundRect {
        rect: Rect::from_points(
            (vec2(PANEL.min.x + 60.0, PANEL.min.y + 40.0) + slide) * k,
            (vec2(PANEL.max.x - 60.0, PANEL.max.y - 40.0) + slide) * k,
        ),
        radius: PANEL_R * k,
        sigma: POOL_SIGMA * k,
        alpha: POOL_ALPHA * eased,
    });
    pools
}

/// What the host draws under the live cluster: the real dash blocker (Phase 8 dome and wash, in
/// the layout's local units) while a blocker row has focus, so its shape and fit can be judged
/// against the cluster. Otherwise nothing: the soft pool that keeps the cluster legible is one
/// of [`pools`].
pub fn live_backing(p: &mut Painter<'_>, blocker: Option<(&ScrimFit, Wash)>) {
    if let Some((fit, wash)) = blocker {
        scrim::draw_scrim(p, fit);
        scrim::draw_wash(p, fit, wash);
    }
}

/// The live layout: the cluster at its real height and scale, gliding to the live zone.
#[must_use]
pub fn live_layout(base: &Layout, anim: &OsdAnim, frame: Frame) -> Layout {
    Layout {
        anchor: vec2(anim.glide.value() * frame.k, base.anchor.y),
        ..*base
    }
}

/// Draws the live-zone overlays and the panel. Call after the live cluster. The black pools
/// under them are not drawn here: see [`pools`].
pub fn ui(p: &mut Painter<'_>, inp: &DrawInput<'_>) {
    let pal = *p.palette();
    let (acc, acc_text) = osd_accent(&pal, inp.fallback_accent);
    let text = p.fonts().role(FontRole::Text);
    let strong = {
        let fonts = p.fonts();
        fonts
            .desc(text)
            .and_then(|d| fonts.find(&d.family, STRONG_WEIGHT, false))
            .unwrap_or(text)
    };
    let ink = Ink {
        pal,
        acc,
        acc_text,
        field: field_colour(acc),
        text,
        strong,
        display: p.fonts().role(FontRole::Display),
    };
    let open = inp.anim.open.progress();
    let eased = 1.0 - (1.0 - open) * (1.0 - open);
    p.save();
    p.set_transform(Affine::scale(inp.frame.k));
    p.set_opacity(eased);
    live_zone(p, inp, &ink);
    p.translate(vec2(inp.frame.ox + (1.0 - eased) * PANEL_SLIDE, 0.0));
    panel(p, inp, &ink);
    p.restore();
    idle_dim(p, inp);
}

/// The OSD's OLED idle dim: turns down the light of everything drawn so far (the live cluster,
/// the echo and the panel) and keeps its coverage, as the dash's own idle dim does. Bloom is
/// added after every draw, so a host draws a dimmed frame without it
/// ([`crate::OsdHost::idle_dim`] under 1).
fn idle_dim(p: &mut Painter<'_>, inp: &DrawInput<'_>) {
    let light = dim_light(inp.idle_dim);
    if light >= 1.0 {
        return;
    }
    let (w, h) = inp.frame.size;
    p.scoped(|p| {
        p.set_transform(Affine::IDENTITY);
        p.set_blend(BlendMode::Multiply);
        p.fill(
            &Shape::rect(Rect::from_xywh(0.0, 0.0, w as f32, h as f32)),
            Color::BLACK.with_alpha(1.0 - light),
        );
    });
}

// ----- live zone -----------------------------------------------------------------------------

/// The live zone's left edge: 5% of the screen, inside what a TV may crop.
const LIVE_X: f32 = 192.0;

fn live_zone(p: &mut Painter<'_>, inp: &DrawInput<'_>, ink: &Ink) {
    let x = LIVE_X;
    if !card_names_live(inp.ctl, inp.cfg, inp.fit) {
        p.text(vec2(x, 196.0), "Live view", &ink.section().paint(ink.label()));
        p.text(
            vec2(x, 270.0),
            inp.live_name,
            &ink.style(ink.display, 54.0, ink.ink(), Align::Left),
        );
    }
    let (dot, status) = match inp.status {
        // The dyno runs on the current car's revs when there is one (the host sets its engine).
        LiveStatus::Dyno => (ink.accent(), paused_words(&inp.ctl.edit.revs)),
        LiveStatus::Telemetry => (ink.pal.roles.go, "Live telemetry"),
    };
    p.fill(&Shape::circle(vec2(x + 8.0, 342.0), 8.0), dot);
    let mut line = Line::new();
    let _ = write!(line, "{status} · {} view", model::view_label(inp.ctl.edit.view));
    p.text(
        vec2(x + 32.0, 342.0),
        line.as_str(),
        &ink.style(ink.text, HINT_CAP, ink.label(), Align::Left),
    );

    let cx = inp.frame.live_centre_x();
    match inp.ctl.mode() {
        Mode::Browse => focus_echo(p, inp, ink, cx),
        Mode::Keyboard => {
            p.text(vec2(cx, 740.0), "Custom name", &centered(ink.echo_label()));
            let name = inp.ctl.keyboard().text.as_str();
            echo_value(p, ink, vec2(cx, 860.0), name, "", ink.ink());
        }
        Mode::Remap => {
            p.text(vec2(cx, 740.0), "New OSD button", &centered(ink.echo_label()));
            let mut l = Line::new();
            let cand = inp.ctl.remap().candidate();
            if cand == 0 {
                let _ = l.write_str("Hold a button");
            } else {
                remap::mask_label(cand, &mut l);
            }
            let paint = if cand == 0 { ink.muted() } else { ink.ink() };
            echo_value(p, ink, vec2(cx, 860.0), l.as_str(), "", paint);
        }
    }
}

/// True while the focused Cluster card names the dash in the live view, so the header leaves its
/// name out. A car's profile can have a dash of its own: then only the header says which one shows.
fn card_names_live(ctl: &OsdController, cfg: &AppConfig, fit: &dyn CockpitFit) -> bool {
    let picked = model::theme_for_view(cfg, ctl.edit.view);
    ctl.mode() == Mode::Browse
        && ctl.focused_row(cfg, fit) == Some(RowId::Cluster)
        && ctl.edit.live_dash.is_none_or(|shown| shown == picked)
}

/// What runs the live view while the game is paused.
fn paused_words(revs: &revs::RevsView) -> &'static str {
    match revs {
        revs::RevsView::Car(_) => "Game paused \u{b7} demo drive with this car's revs",
        revs::RevsView::NoCar | revs::RevsView::Hidden => "Game paused \u{b7} demo drive",
    }
}

fn centered(mut s: TextStyle) -> TextStyle {
    s.align = Align::Center;
    s
}

fn focus_echo(p: &mut Painter<'_>, inp: &DrawInput<'_>, ink: &Ink, cx: f32) {
    let row = inp.ctl.focused_row(inp.cfg, inp.fit);
    // The echo rises on the camera rows and the driving position fades in under it; both ride
    // the same spring, so the view also fades out after the focus leaves those rows.
    let lift = inp.anim.echo_lift.value();
    driving_position(p, inp, ink, row, cx, lift.clamp(0.0, 1.0));
    let Some(row) = row else {
        return;
    };
    // The Cluster row's value is the dash's name, which its card already shows: no second copy
    // (orch-osd OSD+1, "show the name once").
    let ctx = inp.ctl.ctx(inp.cfg, inp.fit);
    let kind = model::kind(row, ctx);
    if kind == RowKind::Carousel {
        return;
    }
    let up = ECHO_LIFT * lift;
    p.text(
        vec2(cx, 740.0 - up),
        model::label(row, inp.fit),
        &centered(ink.echo_label()),
    );
    let mut value = Line::new();
    if model::is_revs_row(row) {
        // The value without its share of the redline (the rev map under it shows that), and
        // before a car what is missing.
        match inp.ctl.edit.revs.car() {
            Some(car) => {
                model::revs_value(row, &inp.ctl.edit, &mut value, false);
                echo_value(p, ink, vec2(cx, 860.0 - up), value.as_str(), "rpm", ink.ink());
                rev_map(p, inp, ink, row, car, cx, REV_MAP_Y - up);
            }
            None => {
                // The row's own value, and what is missing under it (board OSD revs round 1c).
                model::revs_value(row, &inp.ctl.edit, &mut value, false);
                echo_value(p, ink, vec2(cx, 860.0 - up), value.as_str(), "", ink.ink());
                echo_line(p, ink, cx, 1000.0 - up, "No car yet: drive one and its revs show here");
            }
        }
        return;
    }
    model::format_value(row, ctx, &mut value);
    let unit = if let RowKind::Slider(spec) = kind {
        spec.unit
    } else {
        ""
    };
    echo_value(p, ink, vec2(cx, 860.0 - up), value.as_str(), unit, ink.ink());
    if row == RowId::ShiftPoint {
        // Auto is no place on the scale: no empty track, but what Auto means and what wins.
        let auto = inp.cfg.shift_point_pct.is_none();
        let line = if auto {
            "Each car's own: learned, or yours where you set it"
        } else {
            "Every car, except where you set your own"
        };
        echo_line(p, ink, cx, if auto { 1000.0 } else { 1040.0 } - up, line);
        if auto {
            return;
        }
    }
    // The help line is on the focused platter, beside the control it explains, and so is the
    // row's slider, the one slider: the echo shows the value for the couch and what it changes,
    // never a second slider (board OSD batch 3 round 1, audit W12).
    if row == RowId::ClusterHeight {
        default_height_line(p, inp, ink);
    }
}

/// A line of words under the echo's value, centred on `cx` at cap middle `y`.
fn echo_line(p: &mut Painter<'_>, ink: &Ink, cx: f32, y: f32, words: &str) {
    p.text(
        vec2(cx, y),
        words,
        &ink.style(ink.strong, TAG_CAP, ink.label(), Align::Center),
    );
}

/// The rev map's line (4K px below the top), its half width, the shift-light stages' rise
/// above it and their radii, the marks' reach, and the labels' distance from the line.
const REV_MAP_Y: f32 = 1060.0;
const REV_MAP_HALF: f32 = 480.0;
const REV_MAP_STAGE_RISE: f32 = 31.0;
const REV_MAP_STAGE_R: [f32; 3] = [6.0, 8.0, 10.0];
const REV_MAP_MARK: f32 = 46.0;
const REV_MAP_LABEL: f32 = 84.0;
const REV_MAP_SOURCE: f32 = 180.0;

/// The current car's revs on one line under the echo (board OSD revs round 1b), from its idle
/// to its redline: the dyno's rpm as the fill (no knob, so it never reads as a slider), the
/// three shift-light stages (filled, growing), the shift point in the accent above the line,
/// the redline in the warning red below it (hollow while it is the game's figure), the idle at
/// the left end, and where the numbers come from under it all. The focused row's own number is
/// in the echo above, so its mark is named without it.
fn rev_map(p: &mut Painter<'_>, inp: &DrawInput<'_>, ink: &Ink, row: RowId, car: &revs::CarRevsView, cx: f32, y: f32) {
    let idle = car.idle_rpm.max(0.0);
    let red = car.redline_rpm.max(idle + 1.0);
    let (x0, x1) = (cx - REV_MAP_HALF, cx + REV_MAP_HALF);
    let x = |rpm: f32| x0 + (x1 - x0) * ((rpm - idle) / (red - idle)).clamp(0.0, 1.0);
    let tag = |paint: Color, align: Align| ink.style(ink.strong, TAG_CAP, paint, align);
    p.fill(
        &Shape::round_rect(Rect::from_points(vec2(x0, y - 4.0), vec2(x1, y + 4.0)), 4.0),
        ink.quiet(),
    );
    if inp.live_rpm.is_finite() && inp.live_rpm > idle {
        p.fill(
            &Shape::round_rect(
                Rect::from_points(vec2(x0, y - 4.0), vec2(x(inp.live_rpm), y + 4.0)),
                4.0,
            ),
            ink.muted(),
        );
    }
    // No shift cue (lights off, or an EV): no stages and no shift tick; the redline and the
    // limiter stay (board OSD revs round 1d, RL17).
    if !car.no_shift_cue() {
        for (k, r) in revs::LIGHT_STAGES.iter().zip(REV_MAP_STAGE_R) {
            p.fill(
                &Shape::circle(vec2(x(car.shift_rpm * k), y - REV_MAP_STAGE_RISE), r),
                ink.label(),
            );
        }
        let first = x(car.shift_rpm * revs::LIGHT_STAGES[0]);
        p.text(
            vec2(first - 40.0, y - REV_MAP_STAGE_RISE),
            "Lights",
            &tag(ink.tag(), Align::Right),
        );
        let sx = x(car.shift_rpm);
        p.fill(
            &Shape::rect(Rect::from_points(
                vec2(sx - 4.0, y - REV_MAP_MARK),
                vec2(sx + 4.0, y + 4.0),
            )),
            ink.acc,
        );
        let mut l = Line::new();
        let _ = l.write_str("Shift");
        if row != RowId::CarShift {
            let _ = l.write_str(" ");
            revs::write_rpm(car.shift_rpm, &mut l);
        }
        p.text(
            vec2(sx, y - REV_MAP_LABEL),
            l.as_str(),
            &tag(ink.accent(), Align::Right),
        );
    }
    // 8 px marks; the game's redline hollow at 12 px with a 3 px rim, so hollow reads from the
    // couch (board OSD revs round 1c).
    let mark = Rect::from_points(vec2(x1 - 4.0, y - 4.0), vec2(x1 + 4.0, y + REV_MAP_MARK + 4.0));
    let warning = ink.pal.roles.warning;
    if car.redline_from == revs::RedlineFrom::Game {
        p.stroke(&Shape::rect(mark.expand(2.0)), warning, Stroke::inner(3.0));
    } else {
        p.fill(&Shape::rect(mark), warning);
    }
    let mut l = Line::new();
    let _ = l.write_str("Redline");
    if row != RowId::Redline {
        let _ = l.write_str(" ");
        revs::write_rpm(car.redline_rpm, &mut l);
        if car.redline_from == revs::RedlineFrom::Game {
            let _ = l.write_str(" (game)");
        }
    }
    p.text(vec2(x1, y + REV_MAP_LABEL), l.as_str(), &tag(ink.tag(), Align::Right));
    let mut l = Line::new();
    revs::write_rpm(idle, &mut l);
    p.text(vec2(x0, y + REV_MAP_LABEL), l.as_str(), &tag(ink.tag(), Align::Left));
    let source = match (car.mode, car.redline_from) {
        (revs::RevsMode::Manual, _) => "Your numbers for this car",
        (_, revs::RedlineFrom::Learned) => "Learned on this car",
        _ => "The game's redline until learned",
    };
    p.text(vec2(cx, y + REV_MAP_SOURCE), source, &tag(ink.label(), Align::Center));
}

/// The echo's value, its cap middle at `centre`: digits at 110 px, a unit made of letters
/// ("mm", "px") at half size in secondary ink beside them (as a cluster sets "MPH"), and
/// anything wider than [`ECHO_NAME_W`] (a name, a button combination) at 84 px, so a long string
/// never outweighs the live cluster.
fn echo_value(p: &mut Painter<'_>, ink: &Ink, centre: Vec2, text: &str, unit: &str, paint: Color) {
    let unit = unit.trim_start();
    let (number, unit) = match text.strip_suffix(unit) {
        Some(n) if !unit.is_empty() && unit.chars().all(char::is_alphabetic) => (n.trim_end(), unit),
        _ => (if text.is_empty() { " " } else { text }, ""),
    };
    let baseline = centre.y + ECHO_CAP * 0.5;
    let mut style = ink.style(ink.display, ECHO_CAP, paint, Align::Left);
    style.valign = VAlign::Baseline;
    let mut w = p.measure(number, &style).width;
    if w > ECHO_NAME_W {
        style.cap = ECHO_NAME_CAP;
        w = p.measure(number, &style).width;
    }
    let mut unit_style = ink.style(ink.text, ECHO_CAP * 0.5, ink.muted(), Align::Left);
    unit_style.valign = VAlign::Baseline;
    let gap = 18.0;
    let unit_w = if unit.is_empty() {
        0.0
    } else {
        gap + p.measure(unit, &unit_style).width
    };
    let x0 = centre.x - (w + unit_w) * 0.5;
    p.text(vec2(x0, baseline), number, &style);
    if !unit.is_empty() {
        p.text(vec2(x0 + w + gap, baseline), unit, &unit_style);
    }
}

/// The echo value's cap, a name's cap, and how wide a name may be at the full cap.
const ECHO_CAP: f32 = 84.0;
const ECHO_NAME_CAP: f32 = 64.0;
const ECHO_NAME_W: f32 = 480.0;

/// The driving position under the lifted echo (see [`crate::drive`]) at opacity `shown`: the
/// seat and the eye at the seat height, the wheel at its offset, and the cockpit FOV's fan. The
/// part the focused row moves is the one in the accent; on the hood and chase FOV rows nothing
/// in the view is theirs, so it stays in secondary ink as context. Above a raised or enlarged
/// cluster it shrinks to keep clear of it ([`drive_fit`]).
fn driving_position(p: &mut Painter<'_>, inp: &DrawInput<'_>, ink: &Ink, row: Option<RowId>, cx: f32, shown: f32) {
    if shown <= 0.001 {
        return;
    }
    let cfg = inp.cfg;
    let focus = match row {
        Some(RowId::FovCockpit) => drive::Focus::Fov,
        Some(RowId::SeatHeight) => drive::Focus::Seat,
        Some(RowId::WheelOffset) => drive::Focus::Wheel,
        _ => drive::Focus::None,
    };
    // The rows' own ranges: a hand-edited config can hold any finite value, and the view's
    // clearances (the fan under the echo, the legend under the wheel) are proven for these.
    let state = drive::DriveState {
        seat_mm: seat_mm(cfg),
        wheel_mm: (cfg.steering_wheel_offset_y_m * 1000.0).clamp(model::WHEEL.min, model::WHEEL.max),
        default_seat_mm: DEFAULT_SEAT_MM,
        fov_deg: cfg.wheel_less_cockpit_fov,
        focus,
        energy: inp.anim.energy.value(),
    };
    let (scale, fade) = drive_fit(&inp.live, inp.frame, state.seat_mm);
    let shown = shown * fade;
    if shown <= 0.001 {
        return;
    }
    let look = drive::Look {
        accent: ink.acc,
        label: ink.label(),
        muted: ink.muted(),
        ghost: ink.ghost(),
        text: ink.text,
    };
    // Scaled about the middle of its top edge, which stays under the lifted echo.
    let top = vec2(cx, DRIVE_TOP);
    p.save();
    p.translate(top);
    p.scale(scale);
    p.translate(-top);
    let origin = vec2(cx - drive::VIEW.x * 0.5, DRIVE_TOP);
    drive::draw(p, origin, inp.drive, &state, &look, shown);
    p.restore();
}

/// The seat height the view shows (mm), within the Seat height row's range.
fn seat_mm(cfg: &AppConfig) -> f32 {
    (cfg.driver_seat_height_m * 1000.0).clamp(model::SEAT.min, model::SEAT.max)
}

/// How the driving position fits above the live cluster laid out by `live`, with the seat at
/// `seat_mm`: the scale it is drawn at (1 at full size), so that its lowest point keeps
/// [`DRIVE_CLEAR`] above the cluster's envelope, and its opacity (it fades out rather than
/// shrink below [`DRIVE_MIN_SCALE`]). At the default anchor, height and scale it is (1, 1).
#[must_use]
pub fn drive_fit(live: &Layout, frame: Frame, seat_mm: f32) -> (f32, f32) {
    let cluster_top = live.to_target(vec2(0.0, live.envelope.min.y)).y / frame.k.max(1e-6);
    let room = cluster_top - DRIVE_CLEAR - DRIVE_TOP;
    let scale = (room / drive::bottom_at(seat_mm)).clamp(0.0, 1.0);
    let fade = fh6_kit::math::smoothstep(DRIVE_MIN_SCALE - 0.1, DRIVE_MIN_SCALE, scale);
    (scale, fade)
}

/// Where the cluster sits at height offset 0: one marker of the platter floor's light beside the
/// live cluster, brightest at its outer end and fading toward the dash, named over that end
/// (board OSD batch 3 round 1, audit W15: main's dashed line, unlabelled on its left, read as a
/// developer overlay and ran onto the game's minimap). It stands [`GUIDE_CLEAR`] right of the
/// cluster, or left of it when a wide or enlarged dash leaves no room before the live zone's edge.
fn default_height_line(p: &mut Painter<'_>, inp: &DrawInput<'_>, ink: &Ink) {
    // The edited view's anchor (Phase 8 per-view placement); a car profile or a raised dash may
    // move it, and the marker follows what the live view really uses.
    let y = inp.default_y;
    let k = inp.frame.k.max(1e-6);
    let env = inp.live.envelope;
    let left = inp.live.to_target(vec2(env.min.x, 0.0)).x / k - GUIDE_CLEAR;
    let right = inp.live.to_target(vec2(env.max.x, 0.0)).x / k + GUIDE_CLEAR;
    let (near, far, align) = guide_span(left, right, LIVE_ZONE_RIGHT + inp.frame.ox - GUIDE_EDGE);
    let light = ink.field.with_alpha(1.0);
    let ramp = Gradient::linear(vec2(far, y), vec2(near, y))
        .stop(0.0, light)
        .stop(1.0, light.with_alpha(GUIDE_NEAR));
    let bar = Shape::round_rect(
        Rect::from_points(
            vec2(near.min(far), y - GUIDE_W * 0.5),
            vec2(near.max(far), y + GUIDE_W * 0.5),
        ),
        GUIDE_W * 0.5,
    );
    p.glow(&bar, ramp, Glow::new(GUIDE_GLOW, 0.5));
    p.fill(&bar, ramp);
    let mut style = ink.section().paint(ink.label());
    style.align = align;
    p.text(vec2(far, y - GUIDE_LABEL_RISE), "Default height", &style);
}

/// The default-height marker: its space from the live cluster's envelope, its length, its
/// thickness and glow, its light at the cluster's end (a share of the outer end's), how far its
/// label's cap middle sits above it, and how far it keeps from the live zone's right edge.
const GUIDE_CLEAR: f32 = 40.0;
const GUIDE_LEN: f32 = 240.0;
const GUIDE_W: f32 = 3.0;
const GUIDE_GLOW: f32 = 8.0;
const GUIDE_NEAR: f32 = 0.35;
const GUIDE_LABEL_RISE: f32 = 33.0;
const GUIDE_EDGE: f32 = 120.0;

/// The marker's ends (the one by the cluster, the outer one) and its label's alignment: right of
/// the cluster when `right + GUIDE_LEN` is within `limit`, else left of it.
fn guide_span(left: f32, right: f32, limit: f32) -> (f32, f32, Align) {
    if right + GUIDE_LEN <= limit {
        (right, right + GUIDE_LEN, Align::Right)
    } else {
        (left, left - GUIDE_LEN, Align::Left)
    }
}

// ----- panel --------------------------------------------------------------------------------

/// Left and right edges of the glass pieces: wider than the text column, so every label sits
/// under a level face (`TX` is `GLASS_X0 + 52`, past the 36 px rounded edge).
const GLASS_X0: f32 = CX0 - 24.0;
const GLASS_X1: f32 = CX1 + 24.0;
/// Corner radius of the focus platter.
const PLATTER_R: f32 = 44.0;
/// The glass cross-section: rise of the level face, width of the rounded edge, glass below.
const GLASS_RISE: f32 = 14.0;
const GLASS_BEVEL: f32 = 36.0;
const GLASS_BASE: f32 = 4.0;
/// Small pieces (a key cap, the notice pill) have a shallower cross-section.
const KEY_RISE: f32 = 10.0;
const KEY_BEVEL: f32 = 20.0;
/// The tab bar capsule and the hint capsule: tall enough that 34 px type sits on the level face,
/// inside the rounded edge.
const BAR_H: f32 = 112.0;
const HINT_H: f32 = 108.0;
/// The notice pill above the tab bar: centre and height.
const NOTICE_Y: f32 = 140.0;
const NOTICE_H: f32 = 60.0;
/// Padding round the selected tab's label in its animated slot; the underline spans the label.
const TAB_FILL_PAD: f32 = 30.0;
/// The selected tab's underline: its thickness and its centre below the tabs' cap middle.
const TAB_LINE_H: f32 = 6.0;
const TAB_LINE_Y: f32 = 34.0;
/// Black pool behind the control column: core opacity and softness.
const POOL_ALPHA: f32 = 0.78;
const POOL_SIGMA: f32 = 90.0;
/// How far right of its place the panel starts while the OSD opens (4K units).
const PANEL_SLIDE: f32 = 64.0;
/// How far the key light leans (radians) when focus is at the top or bottom of the column.
const PARALLAX_TILT: f32 = 0.07;

/// The OSD's optical glass: the Liquid Glass cluster's studio glass (its map, its lean to the
/// palette's primary colour and its key light, through the cluster's own
/// [`liquid_glass::studio_glass`], so the two stay one material), clear, with no tint of its
/// own because it holds text.
fn osd_glass(p: &Painter<'_>, env: Option<ImageId>, materialize: f32, lean_y: f32) -> OpticalGlass {
    let t = p.tokens();
    let op = &t.optics;
    let mut glass = liquid_glass::studio_glass(t.optical_glass(p.palette()), env, p.palette().primary);
    glass.absorption = [absorption_coefficient(op.clarity, op.tint_depth); 3];
    // Parallax: the key light leans with the focus's height in the column, so its highlights
    // travel round the pieces as focus moves. The environment stays level, as in the cluster.
    liquid_glass::aim_studio(
        &mut glass,
        fh6_kit::LIGHT_REST_AZIMUTH,
        op.key_elevation,
        vec2(PARALLAX_TILT * lean_y.clamp(-1.0, 1.0), 0.0),
    );
    glass.materialize = materialize;
    glass
}

/// The inner light's least strength at the floor (the platter's and a key cap's), how much the
/// energise light adds on top (a share of it) while a value changes, and the height of the band it
/// rises in from the floor: a tall platter stays clear glass above it, whatever the accent.
const INNER_FLOOR: f32 = 0.20;
const ENERGY_GAIN: f32 = 0.5;
const INNER_BAND: f32 = 120.0;
/// The relative luminance the floor of the inner light shows at (over 3:1 against the dark
/// column whatever the accent), the most it reaches while energised (full ink stays over 4:1 on
/// it), and the height of the flat lit band at the floor.
const FOCUS_VALUE_LIFT: f32 = 0.3;
const FLOOR_LUM: f32 = 0.15;
const FLOOR_LUM_MAX: f32 = 0.19;
const FLOOR_BAND: f32 = 24.0;

/// Corner radius of a keyboard key (its glass cap when focused), and the focused key's accent
/// face (its dark letter is over 10:1 on it).
const KEY_R: f32 = 18.0;
const KEY_FACE: f32 = 0.9;

/// How the inner light rises from the top of its band to its flat part: the share of the way,
/// and the share of the floor's strength there (the way to the power 2.6). Its slope grows a
/// little at a time, so no line shows across the glass.
const INNER_RISE: [(f32, f32); 6] = [
    (0.0, 0.0),
    (0.2, 0.0152),
    (0.4, 0.0923),
    (0.6, 0.2650),
    (0.8, 0.5598),
    (1.0, 1.0),
];

/// The light a focused piece gives from within: a glow rising from its floor through the bottom
/// [`INNER_BAND`], under the glass, so the rounded edge bends a band of it into the rim (Liquid
/// Glass "illuminates from within"). `energy` (0..1) raises it while a value is being changed.
fn inner_light(p: &mut Painter<'_>, rect: Rect, radius: f32, ink: &Ink, light: InnerLight) {
    let lift = 1.0 + ENERGY_GAIN * light.energy.clamp(0.0, 1.0);
    // The live car's revs raise the floor through the band full ink still reads on (TV4), and
    // past the shift point the light turns to the shift-light colour, both on springs.
    let field = mix_hue(ink.field, field_colour(ink.pal.shift), light.shift_tint.clamp(0.0, 1.0));
    let lum = FLOOR_LUM + (FLOOR_LUM_MAX - FLOOR_LUM) * light.breath.clamp(0.0, 1.0);
    let floor = lit_alpha(field, lum, INNER_FLOOR, 0.6 + 0.2 * light.breath.clamp(0.0, 1.0));
    let floor = (floor * lift).min(lit_alpha(field, FLOOR_LUM_MAX, INNER_FLOOR, 0.8));
    // A short platter keeps its upper part clear: the band rises at most halfway up it.
    let band = rect.max.y - INNER_BAND.min(rect.height() * 0.5);
    let flat = 1.0 - FLOOR_BAND / (rect.max.y - band).max(FLOOR_BAND);
    let mut rise = Gradient::linear(vec2(0.0, band), vec2(0.0, rect.max.y));
    for (way, share) in INNER_RISE {
        rise = rise.stop(way * flat, field.with_alpha(share * floor));
    }
    p.fill(
        &Shape::round_rect(rect, radius),
        rise.stop(1.0, field.with_alpha(floor)),
    );
}

/// What lights a focused piece from within: the energise light while a value changes, the live
/// revs it breathes with, and how far it has turned to the shift-light colour (each 0..1).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct InnerLight {
    energy: f32,
    breath: f32,
    shift_tint: f32,
}

impl InnerLight {
    fn of(anim: &OsdAnim) -> Self {
        Self {
            energy: anim.energy.value(),
            breath: anim.breath.value(),
            shift_tint: anim.shift_tint.value(),
        }
    }
}

/// The on-screen keyboard's focused key, in panel units (its glass cap's target).
fn key_rect(ctl: &OsdController) -> Rect {
    let kb = ctl.keyboard();
    let (first, span) = keyboard::key_span(kb.row, kb.col);
    key_cell(kb.row, first, span)
}

/// The key of keyboard row `row` that starts at column `first` and spans `span` columns, in
/// panel units: the one grid both the drawn keys and the glass key cap use.
fn key_cell(row: u8, first: u8, span: u8) -> Rect {
    let x0 = CX0 + ((CX1 - CX0) - (10.0 * KEY_W + 9.0 * KEY_GAP)) * 0.5;
    Rect::from_xywh(
        x0 + f32::from(first) * (KEY_W + KEY_GAP),
        ROWS_Y0 + KEYS_TOP + f32::from(row) * (KEY_H + KEY_GAP),
        f32::from(span) * KEY_W + f32::from(span.saturating_sub(1)) * KEY_GAP,
        KEY_H,
    )
}

/// The keyboard's glass key cap where its springs have it (never thinner than 40 px).
fn key_cap(inp: &DrawInput<'_>) -> Rect {
    let [l, t, r, b] = inp.anim.key.map(|s| s.value());
    let (x0, x1) = (l.min(r), l.max(r).max(l.min(r) + 40.0));
    let (y0, y1) = (t.min(b), t.max(b).max(t.min(b) + 40.0));
    Rect::from_points(vec2(x0, y0), vec2(x1, y1))
}

/// Keyboard key size, gap and the keys' top below `ROWS_Y0`.
const KEY_W: f32 = 104.0;
const KEY_H: f32 = 100.0;
const KEY_GAP: f32 = 12.0;
const KEYS_TOP: f32 = 290.0;
/// The words on the keyboard's wide keys (Caps, Space, Delete, Done): the ten-foot floor.
const KEY_WORD_CAP: f32 = 34.0;

/// The focused row's platter, in panel units (content scrolled into place).
fn focus_rect(inp: &DrawInput<'_>) -> Rect {
    let y = ROWS_Y0 - inp.anim.scroll.value();
    let top = inp.anim.focus_top.value();
    let bottom = inp.anim.focus_bot.value().max(top + 40.0);
    Rect::from_points(vec2(GLASS_X0, y + top), vec2(GLASS_X1, y + bottom))
}

fn panel(p: &mut Painter<'_>, inp: &DrawInput<'_>, ink: &Ink) {
    // No panel: a feathered black pool ([`pools`]) keeps the column dark over a bright frame,
    // and on OLED black it is invisible. The rows are light on black; the glass is the
    // navigation: the tab bar, the hint bar and the focus platter.

    // Header and tabs. While the keyboard or remapper has LB/RB, the tabs dim.
    // A notice ("Saved", "Restored") floats above the tab bar in its own glass pill.
    let notice = inp.ctl.notice(inp.now).map(|n| {
        let style = ink.style(ink.text, HINT_CAP, ink.ink(), Align::Center);
        let w = p.measure(n, &style).width + 72.0;
        let pill = Rect::from_center_size(vec2((CX0 + CX1) * 0.5, NOTICE_Y), vec2(w, NOTICE_H));
        p.fill(&Shape::round_rect(pill, NOTICE_H * 0.5), ink.field.with_alpha(0.18));
        p.text(pill.center(), n, &style);
        pill
    });
    let modal = inp.ctl.mode() != Mode::Browse;
    let tab_k = if modal { 0.4 } else { 1.0 };
    let (centres, _, cap) = tab_slots(p.fonts());
    for (i, tab) in Tab::ALL.into_iter().enumerate() {
        let active = tab == inp.ctl.tab();
        let paint = if active { ink.ink() } else { ink.label() };
        p.text(
            vec2(centres[i], TABS_Y),
            tab.label(),
            &ink.style(ink.text, cap, paint.fade(tab_k), Align::Center),
        );
    }

    match inp.ctl.mode() {
        Mode::Browse => rows(p, inp, ink),
        Mode::Keyboard => keyboard_card(p, inp, ink),
        Mode::Remap => remap_card(p, inp, ink),
    }
    hint_bar(p, inp, ink);

    // The glass, in one layer over everything it bends.
    let open = inp.anim.open.progress();
    let grown = 1.0 - (1.0 - open) * (1.0 - open);
    let focus_y = match inp.ctl.mode() {
        Mode::Keyboard => key_cap(inp).center().y,
        _ => focus_rect(inp).center().y,
    };
    let lean = (focus_y - (ROWS_Y0 + ROWS_Y1) * 0.5) / ((ROWS_Y1 - ROWS_Y0) * 0.5);
    let glass = osd_glass(p, inp.env, grown, lean);
    let bar = Rect::from_points(
        vec2(GLASS_X0, TABS_Y - BAR_H * 0.5),
        vec2(GLASS_X1, TABS_Y + BAR_H * 0.5),
    );
    let hint = Rect::from_points(
        vec2(GLASS_X0, HINT_Y - HINT_H * 0.5),
        vec2(GLASS_X1, HINT_Y + HINT_H * 0.5),
    );
    let focus = match inp.ctl.mode() {
        Mode::Browse => {
            Some(Piece::round_rect(focus_rect(inp), PLATTER_R).section(GLASS_RISE, GLASS_BEVEL, GLASS_BASE))
        }
        Mode::Keyboard => Some(Piece::round_rect(key_cap(inp), KEY_R).section(KEY_RISE, KEY_BEVEL, GLASS_BASE)),
        Mode::Remap => None,
    };
    let pieces = [
        Some(Piece::pill(bar).section(GLASS_RISE, GLASS_BEVEL, GLASS_BASE)),
        Some(Piece::pill(hint).section(GLASS_RISE, GLASS_BEVEL, GLASS_BASE)),
        focus,
        notice.map(|r| Piece::pill(r).section(KEY_RISE, KEY_BEVEL, GLASS_BASE)),
    ];
    p.layer(LayerOptions::glass(0.0), |p| {
        for piece in pieces.iter().flatten() {
            p.fill(
                &Shape::Blob {
                    pieces: std::slice::from_ref(piece),
                    smooth: 0.0,
                },
                glass,
            );
        }
    });

    // The selected tab: one accent underline on the bar's face, over the glass so the rounded
    // edge does not bend it, sliding between tabs. The platter stays the only lit field, so
    // there is one focus cue in the menu (orch-osd OSD+3).
    let left = inp.anim.tab_left.value() + TAB_FILL_PAD;
    let right = (inp.anim.tab_right.value() - TAB_FILL_PAD).max(left + TAB_LINE_H);
    let line = Rect::from_points(
        vec2(left, TABS_Y + TAB_LINE_Y - TAB_LINE_H * 0.5),
        vec2(right, TABS_Y + TAB_LINE_Y + TAB_LINE_H * 0.5),
    );
    p.fill(&Shape::round_rect(line, TAB_LINE_H * 0.5), ink.acc.fade(tab_k));
}

/// How much of a row (or its section heading) shows at the viewport's edges: it fades as it
/// nears the top or the bottom and is gone by the time the edge would cut it, so no knob or
/// glyph is ever sliced by a straight line.
fn edge_fade(top: f32, bottom: f32) -> f32 {
    let from_top = fh6_kit::math::smoothstep(ROWS_Y0 - 12.0, ROWS_Y0 + EDGE_FADE, top);
    let from_bottom = 1.0 - fh6_kit::math::smoothstep(ROWS_Y1 - EDGE_FADE, ROWS_Y1, bottom);
    from_top * from_bottom
}

/// How far a row's text sits inside its own top and bottom (4K units): the label's cap top and
/// the help line's or the knob's lowest point all lie at least this far in.
const ROW_INSET: f32 = 30.0;

/// How much of a band of text (`lo` to `hi`, screen y) may show against the focus platter: all
/// of it when it sits inside the platter at least 20 px from both rims, or outside it at least
/// 44 px from the nearer rim (the reach of the rim's mirrored ghost), and none while a rim
/// crosses it. Between those it fades, so the hide is continuous as the platter moves.
fn rim_clear(lo: f32, hi: f32, platter: Rect) -> f32 {
    let (top, bottom) = (platter.min.y, platter.max.y);
    if lo >= top && hi <= bottom {
        fh6_kit::math::smoothstep(4.0, 20.0, (lo - top).min(bottom - hi))
    } else if hi <= top {
        fh6_kit::math::smoothstep(8.0, 44.0, top - hi)
    } else if lo >= bottom {
        fh6_kit::math::smoothstep(8.0, 44.0, lo - bottom)
    } else {
        0.0
    }
}

/// How far from the viewport's edges a row fades out (4K units).
const EDGE_FADE: f32 = 40.0;
/// The scroll bar: its x (64 px clear of the glass) and its share of secondary ink.
const SCROLL_X: f32 = GLASS_X1 + 64.0;
const SCROLL_INK: f32 = 0.5;
/// The scroll bar's strength at rest, as a share of its strength while the list moves.
const SCROLL_REST: f32 = 0.45;

fn rows(p: &mut Painter<'_>, inp: &DrawInput<'_>, ink: &Ink) {
    let fit = inp.fit;
    let ctx = inp.ctl.ctx(inp.cfg, fit);
    let list = model::rows(inp.ctl.tab(), ctx);
    let fi = inp.ctl.focus_index(&list);
    let (geo, total) = geometry(&list, ctx, fi);
    let mut heading = Line::new();
    let scroll = inp.anim.scroll.value();
    let visible = ROWS_Y1 - ROWS_Y0;

    p.save();
    // Wide enough for the scroll bar, 64 px right of the glass.
    p.clip(
        Rect::from_points(vec2(PANEL.min.x, ROWS_Y0 - 12.0), vec2(SCROLL_X + 8.0, ROWS_Y1)),
        0.0,
    );
    p.set_opacity(inp.anim.tab_fade.progress());

    let platter = focus_rect(inp);
    inner_light(p, platter, PLATTER_R, ink, InnerLight::of(inp.anim));

    for (i, row) in list.as_slice().iter().enumerate() {
        let g = geo[i];
        let top = ROWS_Y0 + g.top - scroll;
        if top + g.h < ROWS_Y0 - SECTION_GAP - g.gap || top > ROWS_Y1 {
            continue;
        }
        // While the platter travels, a row its rim passes over hides, so no text is ever seen
        // squeezed in the rim; at rest every row clears it.
        let k = edge_fade(top, top + g.h) * rim_clear(top + ROW_INSET, top + g.h - ROW_INSET, platter);
        model::section_text(*row, &inp.ctl.edit, &mut heading);
        if !heading.as_str().is_empty() {
            // Above the clear space a focused row keeps, so it stays 64 px from the platter. A
            // heading shows only with its row, so a list never ends on a heading.
            let y = top - g.gap - 30.0;
            let kh = edge_fade(y - 18.0, y + 18.0).min(k) * rim_clear(y - 18.0, y + 18.0, platter);
            if kh > 0.01 {
                p.save();
                p.set_opacity(kh);
                fit_width(p, &mut heading, &ink.section(), VX - TX);
                p.text(vec2(TX, y), heading.as_str(), &ink.section());
                p.restore();
            }
        }
        if k > 0.01 {
            p.save();
            p.set_opacity(k);
            draw_row(p, inp, ink, *row, top, i == fi);
            p.restore();
        }
    }

    // The scroll bar, only when the list scrolls: quiet at rest, so it still says there is more,
    // and full for a moment after the list moves.
    let shown = SCROLL_REST + (1.0 - SCROLL_REST) * inp.anim.scrollbar.value().clamp(0.0, 1.0);
    if total > visible {
        p.fill(
            &Shape::line(vec2(SCROLL_X, ROWS_Y0), vec2(SCROLL_X, ROWS_Y1), 3.0),
            ink.quiet().fade(shown),
        );
        let h = visible * visible / total;
        let y = ROWS_Y0 + (visible - h) * (scroll / (total - visible).max(1.0)).clamp(0.0, 1.0);
        p.fill(
            &Shape::round_rect(Rect::from_xywh(SCROLL_X - 3.0, y, 6.0, h), 3.0),
            ink.muted().fade(SCROLL_INK * shown),
        );
    }
    p.restore();
}

/// Shortens `line` with an ellipsis until it is at most `width` wide in `style` (a long car
/// name in the "This car" heading). Allocation-free; measures only a line that is too wide.
fn fit_width(p: &Painter<'_>, line: &mut Line, style: &TextStyle, width: f32) {
    if p.measure(line.as_str(), style).width <= width {
        return;
    }
    let full = *line;
    let (mut lo, mut hi) = (0, full.char_count());
    // The longest prefix that fits with the ellipsis.
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        *line = full;
        line.truncate_chars(mid);
        let _ = line.write_str("\u{2026}");
        if p.measure(line.as_str(), style).width <= width {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    *line = full;
    line.truncate_chars(lo);
    let trimmed = line.as_str().trim_end().chars().count();
    line.truncate_chars(trimmed);
    let _ = line.write_str("\u{2026}");
}

/// The hue track: the colour wheel at full saturation, so the position reads from the couch.
fn hue_track(rect: Rect) -> Gradient {
    let mut g = Gradient::linear(vec2(rect.min.x, 0.0), vec2(rect.max.x, 0.0));
    for i in 0..=6u8 {
        let t = f32::from(i) / 6.0;
        let [r, gg, b] = crate::palette_edit::Hsv {
            h: t * 358.0,
            s: 1.0,
            v: 1.0,
        }
        .to_rgb();
        g = g.stop(t, Color::srgb8(r, gg, b, 255));
    }
    g
}

/// A slider's knob: its radius on the focused row and on the others.
const KNOB_R: f32 = 22.0;
const KNOB_R_QUIET: f32 = 15.0;

/// A source tag ("Learned", "Yours") left of a value that starts at `value_left`, kept
/// [`LABEL_GAP`] clear of the label that ends at `label_right`. A tag that would come closer
/// is left out: that happens only on the focused row, whose larger value is longer and whose
/// help line names the source.
fn value_tag(p: &mut Painter<'_>, ink: &Ink, ctx: Ctx<'_>, row: RowId, label_right: f32, value_left: f32, ly: f32) {
    let Some(t) = model::tag(row, ctx) else {
        return;
    };
    let style = ink.style(ink.strong, TAG_CAP, ink.tag(), Align::Right);
    if value_left - TAG_GAP - p.measure(t, &style).width >= label_right + LABEL_GAP {
        p.text(vec2(value_left - TAG_GAP, ly), t, &style);
    }
}

/// The least clear space between a row's label and what sits right of it.
const LABEL_GAP: f32 = 48.0;

/// A source tag's cap (the heading's size, SemiBold) and its gap to the value.
const TAG_CAP: f32 = 34.0;
const TAG_GAP: f32 = 28.0;

fn draw_row(p: &mut Painter<'_>, inp: &DrawInput<'_>, ink: &Ink, row: RowId, top: f32, focused: bool) {
    let ctx = inp.ctl.ctx(inp.cfg, inp.fit);
    let kind = model::kind(row, ctx);
    let mut help_buf = Line::new();
    let help = (focused && model::help_line(row, ctx, &mut help_buf)).then(|| help_buf.as_str());
    let place = row_place(row, kind, focused, help.is_some());
    // Before a car the current car's rows have nothing to show: their label and dash are quiet.
    let quiet = !focused && model::is_revs_row(row) && row != RowId::Revs && inp.ctl.edit.revs.car().is_none();
    let ly = top + place.label;
    // Focus reads by size as well as by the platter: the focused label and value are a step up.
    let (label_cap, value_cap) = if focused {
        (FOCUS_CAP, FOCUS_CAP)
    } else {
        (LABEL_CAP, VALUE_CAP)
    };
    let label_paint = if focused {
        ink.ink()
    } else if quiet {
        ink.tag()
    } else {
        ink.label()
    };
    let label_rect = p.text(
        vec2(TX, ly),
        model::label(row, inp.fit),
        &ink.style(ink.text, label_cap, label_paint, Align::Left),
    );
    let mut value = Line::new();
    model::format_value(row, ctx, &mut value);
    // Unfocused values carry a setting the driver reads from the couch: label ink, not secondary
    // (secondary measured 3.9:1 at the blur gate).
    // The focused value is the accent lifted toward white: plain accent on the lit platter
    // measured 4.4:1 at the blur gate.
    let value_paint = if focused && matches!(kind, RowKind::Info) {
        // A value left and right cannot change is white, as its label: the accent says it moves
        // (board OSD revs round 1c).
        ink.ink()
    } else if focused {
        ink.accent().lerp(ink.ink(), FOCUS_VALUE_LIFT)
    } else if quiet {
        ink.tag()
    } else {
        ink.label()
    };
    let vstyle = ink.style(ink.text, value_cap, value_paint, Align::Right);
    let shown = model::arrows(row, ctx);
    match kind {
        RowKind::Slider(spec) => {
            let r = p.text(vec2(VX, ly), value.as_str(), &vstyle);
            value_tag(p, ink, ctx, row, label_rect.max.x, r.min.x, ly);
            arrows(p, shown, r.min.x, ly, if focused { value_paint } else { ink.quiet() });
            let ty = top + place.track;
            let track = Rect::from_xywh(TX, ty - 5.0, VX - TX, 10.0);
            // The knob travels inside the track, so at either end it stays within the column.
            let x_at = |v: f32| TX + KNOB_R + (VX - TX - 2.0 * KNOB_R) * spec.fraction(v);
            // Auto (the Every car shift point) is no place on the scale: no knob and no fill
            // (board OSD revs round 1d); a % puts the knob back from 80%.
            let auto = row == RowId::ShiftPoint && inp.cfg.shift_point_pct.is_none();
            let thumb = if auto {
                vec2(track.min.x, ty)
            } else {
                vec2(x_at(model::slider_value(row, ctx)), ty)
            };
            if row == RowId::Hue {
                // On a dark bed, so its blue-to-magenta half keeps a body over the platter's light.
                let bed = track.expand(4.0);
                p.fill(&Shape::round_rect(bed, 9.0), Color::BLACK.with_alpha(0.7));
                p.fill(&Shape::round_rect(track, 5.0), hue_track(track));
            } else {
                // The unfilled part is an outlined slot (over 3:1 on the platter too); only the
                // focused row is in the accent, the others keep their value in quiet ink.
                // Unfocused, the unfilled part is a 2 px line, so filled and unfilled differ by
                // shape as well as by ink.
                if focused {
                    p.fill(&Shape::round_rect(track, 5.0), ink.ghost());
                    p.stroke(&Shape::round_rect(track, 5.0), ink.muted(), Stroke::inner(2.0));
                } else {
                    p.fill(
                        &Shape::line(vec2(thumb.x, ty), vec2(track.max.x - 1.0, ty), 2.0),
                        ink.quiet(),
                    );
                }
                p.fill(
                    &Shape::round_rect(Rect::from_points(track.min, vec2(thumb.x, track.max.y)), 5.0),
                    if focused { ink.acc } else { ink.quiet() },
                );
            }
            if let Some(default) = model::slider_default(row, ctx) {
                let at = x_at(default);
                p.fill(
                    &Shape::round_rect(Rect::from_xywh(at - 1.0, ty - 14.0, 2.0, 28.0), 1.0),
                    ink.muted(),
                );
            }
            if auto {
                // No knob.
            } else if focused {
                // The energise light: only while the value changes (no ring, no glow at rest).
                let energy = inp.anim.energy.value().clamp(0.0, 1.0);
                if energy > 0.01 {
                    p.glow(&Shape::circle(thumb, KNOB_R), ink.acc, Glow::new(10.0, 0.5 * energy));
                }
                // A dark ring keeps the knob apart from its own glow with any accent.
                p.fill(&Shape::circle(thumb, KNOB_R + 2.0), on_accent(ink));
                p.fill(&Shape::circle(thumb, KNOB_R), ink.ink());
            } else {
                // Opaque, so the default tick never shows through it.
                p.fill(&Shape::circle(thumb, KNOB_R_QUIET), Color::BLACK);
                p.fill(&Shape::circle(thumb, KNOB_R_QUIET), ink.muted());
            }
            if let Some(help) = help {
                p.text(vec2(TX, top + place.help), help, &help_style(ink));
            }
            return;
        }
        RowKind::Toggle => {
            let on = model::toggle_on(row, ctx);
            let pill = Rect::from_xywh(VX - 96.0, ly - 24.0, 96.0, 48.0);
            // On and focused: a dark knob on the lit pill. On and unfocused: an ink knob on a
            // dimmed pill. Off: an outlined pill with the knob at the left. Each over 3:1.
            let (pill_paint, knob_paint) = match (on, focused) {
                (true, true) => (ink.acc, on_accent(ink)),
                (true, false) => (ink.acc.fade(0.4), ink.ink()),
                (false, _) => (ink.ghost(), ink.muted()),
            };
            p.fill(&Shape::round_rect(pill, 24.0), pill_paint);
            if !on {
                let outline = if focused { ink.muted() } else { ink.quiet() };
                p.stroke(&Shape::round_rect(pill, 24.0), outline, Stroke::inner(2.0));
            }
            let knob = vec2(if on { pill.max.x - 24.0 } else { pill.min.x + 24.0 }, ly);
            p.fill(&Shape::circle(knob, 18.0), knob_paint);
            p.text(vec2(pill.min.x - 24.0, ly), value.as_str(), &vstyle);
        }
        // Focused, the Cluster row is its card: the count, three live thumbnails and their names.
        RowKind::Carousel if focused => cluster_card(p, inp, ink, top, ly),
        RowKind::Choice | RowKind::Carousel => {
            // Unfocused, the Cluster row reads like a choice: "Liquid Glass · 1 of 1".
            let r = p.text(vec2(VX, ly), value.as_str(), &vstyle);
            arrows(p, shown, r.min.x, ly, if focused { ink.accent() } else { ink.quiet() });
            if row == RowId::CharmStyle {
                charm_strip(p, inp, ink, r.min.x - 72.0, ly, focused);
            }
        }
        RowKind::Action => {
            let r = p.text(vec2(VX, ly), value.as_str(), &vstyle);
            arrows(p, shown, r.min.x, ly, value_paint);
        }
        RowKind::Info if row == RowId::FaceButtons => {
            p.text(vec2(VX, ly), value.as_str(), &vstyle);
            face_buttons(p, ink, top + place.track);
        }
        RowKind::Info if row != RowId::FactorySwatches => {
            let r = p.text(vec2(VX, ly), value.as_str(), &vstyle);
            value_tag(p, ink, ctx, row, label_rect.max.x, r.min.x, ly);
        }
        RowKind::Info => {
            let pal = ink.pal;
            for (i, c) in [pal.shift, pal.accent, pal.secondary, pal.primary]
                .into_iter()
                .enumerate()
            {
                let centre = vec2(VX - 22.0 - i as f32 * 60.0, ly);
                p.fill(&Shape::circle(centre, 22.0), c);
                p.stroke(&Shape::circle(centre, 22.0), ink.hair(), Stroke::rim_px(1.0));
            }
        }
    }
    // The Cluster card has no help line: its count and names say what left and right do.
    if let Some(help) = help.filter(|_| kind != RowKind::Carousel) {
        p.text(vec2(TX, top + place.help), help, &help_style(ink));
    }
}

/// The help line on the focused platter: full ink (secondary ink drops under 4.5:1 there) in
/// SemiBold, whose strokes keep their light through the blur gate over the platter's inner light
/// (board OSD batch 3 round 1: 5.1 to 6.2:1, the regular face 4.5 to 5.1:1).
fn help_style(ink: &Ink) -> TextStyle {
    ink.style(ink.strong, HELP_CAP, ink.ink(), Align::Left)
}

/// The face buttons' row (Controls, Gearbox): its height, its label's cap middle and its second
/// line's centre below the row's top, 84 px under the label (board OSD+4 round 1). Focused, the
/// rings' lowest point stays 38 px inside the platter's rim.
const FACE_ROW_H: f32 = 220.0;
const FACE_LABEL_Y: f32 = 66.0;
const FACE_LINE_Y: f32 = 150.0;
/// A face button's ring: its radius and line, the space from the ring to its word, and from the
/// word to the next ring.
const FACE_RING_R: f32 = 32.0;
const FACE_RING_LINE: f32 = 3.0;
const FACE_WORD_GAP: f32 = 16.0;
const FACE_NEXT_GAP: f32 = 32.0;
/// The face buttons' line is secondary to its row: ink at this share, a step under label ink
/// (5.7:1 at the glance gate on the lit platter; 82% measured 5.3:1 there, secondary ink 4.6:1).
const FACE_INK: f32 = 0.9;
/// What each face button does in the car, in the order the line shows them.
const FACE_BUTTONS: [(&str, &str); 4] = [
    ("B", "upshift"),
    ("X", "downshift"),
    ("A", "handbrake"),
    ("Y", "rewind"),
];

/// The face buttons' line at `cy`: each button a ring with its letter, then what it does in the
/// car. Pictures only: the OSD never reads A, B, X or Y.
fn face_buttons(p: &mut Painter<'_>, ink: &Ink, cy: f32) {
    let paint = ink.pal.roles.ink.with_alpha(FACE_INK);
    let letter = ink.style(ink.strong, HINT_CAP, paint, Align::Center);
    let word = ink.style(ink.text, HINT_CAP, paint, Align::Left);
    let mut x = TX;
    for (button, does) in FACE_BUTTONS {
        let c = vec2(x + FACE_RING_R, cy);
        p.stroke(&Shape::circle(c, FACE_RING_R), paint, Stroke::inner(FACE_RING_LINE));
        p.text(c, button, &letter);
        let r = p.text(vec2(c.x + FACE_RING_R + FACE_WORD_GAP, cy), does, &word);
        x = r.max.x + FACE_NEXT_GAP;
    }
}

/// The Charm style row's picker: the charms the edited dash offers (only those), drawn flat and
/// right-aligned to `right`, the chosen one outlined. While the row is focused the chosen charm
/// swings a little as the value changes (the row's energy light), and settles.
fn charm_strip(p: &mut Painter<'_>, inp: &DrawInput<'_>, ink: &Ink, right: f32, ly: f32, focused: bool) {
    use fh6_clusters::common::charm;
    let Some((_, fit)) = model::charm_offer(inp.cfg, &inp.ctl.edit) else {
        return;
    };
    let theme = model::theme_for_view(inp.cfg, inp.ctl.edit.view);
    let chosen = charm::chosen(inp.cfg, theme, fit);
    const CELL: f32 = 64.0;
    const ICON: f32 = 48.0;
    let swing = if focused {
        0.35 * inp.anim.energy.value().clamp(0.0, 1.0)
    } else {
        0.0
    };
    for (i, c) in fit.charms.iter().rev().enumerate() {
        let centre = vec2(right - CELL * 0.5 - i as f32 * (CELL + 12.0), ly);
        let cell = Rect::from_center_size(centre, vec2(CELL, CELL));
        let picked = chosen == Some(*c);
        if picked {
            let outline = if focused { ink.accent() } else { ink.muted() };
            p.stroke(&Shape::round_rect(cell, 12.0), outline, Stroke::inner(2.0));
        }
        let colours = charm::ink(*c, ink.pal.shift);
        p.save();
        p.translate(vec2(centre.x, cell.min.y + (CELL - ICON) * 0.5));
        if picked && swing > 0.0 {
            p.rotate_about(-swing, Vec2::ZERO);
        }
        charm::draw_flat(p, *c, ICON, &colours, &charm::Fob::default());
        p.restore();
    }
}

/// The arrows beside a value that starts at `value_left`: left and right, each where a press does
/// something ([`model::arrows`]). Every value ends at [`VX`], so the right one stands in the gutter.
fn arrows(p: &mut Painter<'_>, (left, right): (bool, bool), value_left: f32, ly: f32, paint: Color) {
    if left {
        chevron(p, vec2(value_left - 36.0, ly), -1.0, paint);
    }
    if right {
        chevron(p, vec2(CX1 - 28.0, ly), 1.0, paint);
    }
}

fn chevron(p: &mut Painter<'_>, tip: Vec2, dir: f32, paint: Color) {
    let pts = [tip, tip + vec2(-18.0 * dir, -16.0), tip + vec2(-18.0 * dir, 16.0)];
    p.fill(&Shape::Polygon { points: &pts }, paint);
}

// ----- the Cluster card (orch-osd board OSD+2 round 3) ---------------------------------------
//
// Every place is below the focused row's top, which is the platter's top edge.

/// The focused Cluster row's height: its card, the platter's padding included.
const CARD_H: f32 = 592.0;
/// The card's header, the label left and the count right: their cap middle.
const CARD_HEAD_Y: f32 = 66.0;
/// The count's right edge: the column of the other rows' chevron tips, 52 px inside the
/// platter's outline.
const COUNT_RIGHT: f32 = CX1 - 28.0;
/// The centre card (the selected dash): size and centre.
const CENTRE_W: f32 = 600.0;
const CENTRE_H: f32 = 256.0;
const CENTRE_Y: f32 = 338.0;
/// The side cards (the previous and next shipped dash): size, the gap to the centre card, and how
/// far their centres sit above the centre card's.
const SIDE_W: f32 = 300.0;
const SIDE_H: f32 = 126.0;
const SIDE_GAP: f32 = 24.0;
const SIDE_RISE: f32 = 54.0;

/// How a card of the Cluster card is drawn: corner radius, its face (black's alpha), and its rim,
/// `rim_px` device pixels wide, in muted ink (`bright_rim`, the centre card) or hairline ink.
#[derive(Debug, Clone, Copy)]
struct CardLook {
    radius: f32,
    face: f32,
    rim_px: f32,
    bright_rim: bool,
    /// Text under this cap height (target px) is left out of the card's dash.
    min_text_px: f32,
}

/// The centre card: an opaque face and a 3 px muted rim that marks the selected dash.
const CENTRE_LOOK: CardLook = CardLook {
    radius: 20.0,
    face: 1.0,
    rim_px: 3.0,
    bright_rim: true,
    min_text_px: CENTRE_MIN_TEXT_PX,
};
/// A side card: a 62% face and a 2 px hairline rim.
const SIDE_LOOK: CardLook = CardLook {
    radius: 16.0,
    face: 0.62,
    rim_px: 2.0,
    bright_rim: false,
    min_text_px: THUMB_MIN_TEXT_PX,
};
/// How far a side card's centre sits from the column's middle.
const SIDE_DX: f32 = CENTRE_W * 0.5 + SIDE_GAP + SIDE_W * 0.5;
/// A neighbour from another category: its category's name over its card (cap middle) in SemiBold
/// and tag ink, a tag rather than a third line of the dash's name (the cold read of 2026-12-16), and a
/// divider between it and the centre card, halfway across the gap, from `DIVIDER_TOP` to
/// `DIVIDER_BOTTOM` (the centre card's bottom), `DIVIDER_W` wide.
const CROSSING_LABEL_Y: f32 = 172.0;
const DIVIDER_DX: f32 = CENTRE_W * 0.5 + SIDE_GAP * 0.5;
const DIVIDER_TOP: f32 = 147.0;
const DIVIDER_BOTTOM: f32 = CENTRE_Y + CENTRE_H * 0.5;
const DIVIDER_W: f32 = 2.0;
/// A side card's name: cap (the ten-foot floor; it never shrinks), the first line's cap middle,
/// the second line's spacing, and the widest one line may be (the card plus 12 px each side).
const SIDE_NAME_CAP: f32 = 34.0;
const SIDE_NAME_Y: f32 = 387.0;
const SIDE_NAME_LEAD: f32 = 50.0;
const SIDE_NAME_W: f32 = SIDE_W + 24.0;
/// The centre card's name, under it (cap middle): SemiBold, as large as the focused row's words
/// (board Fewer presses r1; while it shows, the live zone's header leaves the name out).
const CARD_NAME_Y: f32 = 511.0;
/// The least it shrinks to.
const CARD_NAME_MIN_CAP: f32 = 40.0;

/// The cap height of the centre card's name, for one `width` px wide at [`FOCUS_CAP`]: as large as
/// its card takes. The longest names run a little past the card at the least size, never cut short.
fn card_name_cap(width: f32) -> f32 {
    (FOCUS_CAP * CENTRE_W / width.max(1.0)).clamp(CARD_NAME_MIN_CAP, FOCUS_CAP)
}

/// Text under this size in a thumbnail draws as a grey bar: thumbnails keep the gear, the speed
/// and the shapes.
const THUMB_MIN_TEXT_PX: f32 = 12.0;
/// The centre card's text floor: it shows the chosen dash at 0.42x, where a 12 px floor left
/// its labels and pods empty (audit W6); at 7 px they draw, as on the board, while the live view
/// beside the panel shows the dash at full size.
const CENTRE_MIN_TEXT_PX: f32 = 7.0;

/// A side card's name: one line when it is within `max_w`, else two lines split at the space
/// that keeps the longer line shortest. Never cut short: a name with no space stays one line.
fn split_name(name: &str, max_w: f32, width: impl Fn(&str) -> f32) -> (&str, Option<&str>) {
    if width(name) <= max_w {
        return (name, None);
    }
    let mut best: Option<(f32, usize)> = None;
    for (i, _) in name.match_indices(' ') {
        let longer = width(&name[..i]).max(width(&name[i + 1..]));
        if best.is_none_or(|(w, _)| longer < w) {
            best = Some((longer, i));
        }
    }
    match best {
        Some((_, i)) => (&name[..i], Some(&name[i + 1..])),
        None => (name, None),
    }
}

/// The focused Cluster row's card: the count right of the label ("2 of 3", the dash's place
/// among its category's shipped dashes), the selected dash's live thumbnail in its bright rim, and
/// the previous and next shipped dash at either side, smaller and a little higher, each named under
/// its card. A neighbour from another category carries that category's name over its card and a
/// divider between it and the centre card. `ly` is the header's cap middle.
fn cluster_card(p: &mut Painter<'_>, inp: &DrawInput<'_>, ink: &Ink, top: f32, ly: f32) {
    let theme = model::theme_for_view(inp.cfg, inp.ctl.edit.view);
    let category = model::theme_category(theme);
    let mut count = Line::new();
    model::write_place(theme, &mut count);
    p.text(
        vec2(COUNT_RIGHT, ly),
        count.as_str(),
        &ink.style(ink.text, FOCUS_CAP, ink.ink(), Align::Right),
    );

    let mid = (CX0 + CX1) * 0.5;
    let side_y = top + CENTRE_Y - SIDE_RISE;
    let side_style = ink.style(ink.text, SIDE_NAME_CAP, ink.ink(), Align::Center);
    let tag_style = ink.style(ink.strong, SIDE_NAME_CAP, ink.tag(), Align::Center);
    for (cell, step) in [(&inp.thumbs[0], -1), (&inp.thumbs[2], 1)] {
        let side = model::theme_step(theme, step);
        if side == theme {
            // One shipped dash: it has no neighbours.
            continue;
        }
        let dir = step as f32;
        let x = mid + dir * SIDE_DX;
        let rect = Rect::from_center_size(vec2(x, side_y), vec2(SIDE_W, SIDE_H));
        thumb_card(p, inp, ink, rect, SIDE_LOOK, cell.as_ref());
        let name = model::theme_label(side);
        let (first, second) = split_name(name, SIDE_NAME_W, |s| p.measure(s, &side_style).width);
        p.text(vec2(x, top + SIDE_NAME_Y), first, &side_style);
        if let Some(second) = second {
            p.text(vec2(x, top + SIDE_NAME_Y + SIDE_NAME_LEAD), second, &side_style);
        }
        let side_category = model::theme_category(side);
        if side_category != category {
            if let Some(c) = side_category {
                p.text(vec2(x, top + CROSSING_LABEL_Y), c.label(), &tag_style);
            }
            let dx = mid + dir * DIVIDER_DX;
            p.fill(
                &Shape::line(vec2(dx, top + DIVIDER_TOP), vec2(dx, top + DIVIDER_BOTTOM), DIVIDER_W),
                ink.hair(),
            );
        }
    }

    let centre = Rect::from_center_size(vec2(mid, top + CENTRE_Y), vec2(CENTRE_W, CENTRE_H));
    thumb_card(p, inp, ink, centre, CENTRE_LOOK, inp.thumbs[1].as_ref());
    let name = model::theme_label(theme);
    let mut style = ink.style(ink.strong, FOCUS_CAP, ink.ink(), Align::Center);
    style.cap = card_name_cap(p.measure(name, &style).width);
    p.text(vec2(mid, top + CARD_NAME_Y), name, &style);
}

/// One card of the Cluster card: a dark face, the dash drawn live inside it when its thumbnail
/// is ready, and its rim (`look`).
fn thumb_card(
    p: &mut Painter<'_>,
    inp: &DrawInput<'_>,
    ink: &Ink,
    rect: Rect,
    look: CardLook,
    cell: Option<&Thumb<'_>>,
) {
    let radius = look.radius;
    p.fill(&Shape::round_rect(rect, radius), Color::BLACK.with_alpha(look.face));
    if let Some(t) = cell {
        p.save();
        p.clip(rect, radius);
        thumb_dash(p, t, rect, look.min_text_px, inp.frame);
        p.restore();
    }
    let rim = if look.bright_rim { ink.muted() } else { ink.hair() };
    p.stroke(&Shape::round_rect(rect, radius), rim, Stroke::rim_px(look.rim_px));
}

/// Draws the dash of `t` so that its own envelope fills the card `rect` (a hood dash's is wider
/// than the cockpit's), its centre on the card's centre, without text smaller than `min_text_px`.
/// It sets the painter's transform: call it between `save` and `restore`.
fn thumb_dash(p: &mut Painter<'_>, t: &Thumb<'_>, rect: Rect, min_text_px: f32, frame: Frame) {
    let size = rect.size();
    let world = p.current_transform();
    let (view, env) = thumb_envelope(t.theme);
    let local = THUMB_FILL * (size.x / env.width()).min(size.y / env.height());
    let s = world.scale_factor() * local;
    let c = world.apply(rect.center() - env.center() * local);
    // Thumbnails skip their glass backdrops: each would copy and blur the whole frame.
    p.set_backdrops(false);
    p.set_min_text_px(min_text_px * world.scale_factor());
    p.set_transform(Affine::scale(s).then(&Affine::translate(c)));
    let mut layout = Layout::centered(c, s, frame.size);
    layout.view = view;
    layout.envelope = env;
    t.cluster.draw(p, &layout);
}

/// Whether the next frame has every picture and letter of `t` on the middle card, the largest of
/// the three ([`Kit::rehearse`]).
pub(crate) fn rehearse_thumb(kit: &mut Kit, awaited: &mut Awaited, t: &Thumb<'_>, frame: Frame) -> bool {
    let card = Rect::from_center_size(vec2(0.0, 0.0), vec2(CENTRE_W, CENTRE_H));
    let world = Layout::centered(vec2(0.0, 0.0), 1.0, frame.size);
    kit.rehearse(awaited, &world, |p| {
        thumb_dash(p, t, card, CENTRE_LOOK.min_text_px, frame);
    })
}

/// The view and envelope a thumbnail of `theme` draws in: the hood's for a dash whose catalog row
/// offers the hood alone (Bonnet Line), else the cockpit's.
fn thumb_envelope(theme: ClusterTheme) -> (View, Rect) {
    let hood_only =
        fh6_clusters::catalog::entry(theme).is_some_and(|e| e.views.hood && !e.views.cockpit && !e.views.raised_hud);
    let ([x, y, w, h], view) = if hood_only {
        (HOOD_ENVELOPE, View::Hood)
    } else {
        (COCKPIT_ENVELOPE, View::Cockpit)
    };
    (view, Rect::from_xywh(x, y, w, h))
}

fn keyboard_card(p: &mut Painter<'_>, inp: &DrawInput<'_>, ink: &Ink) {
    let kb = inp.ctl.keyboard();
    p.text(
        vec2(TX, ROWS_Y0 + 40.0),
        "Custom name",
        &ink.style(ink.text, LABEL_CAP, ink.ink(), Align::Left),
    );
    // A hairline field: the focused key and its glass cap are the strong edges here.
    let field = Rect::from_xywh(CX0, ROWS_Y0 + 92.0, CX1 - CX0, 128.0);
    p.stroke(&Shape::round_rect(field, 26.0), ink.hair(), Stroke::rim_px(1.0));
    let text_style = ink.style(ink.display, 58.0, ink.ink(), Align::Left);
    let r = p.text(
        vec2(field.min.x + 36.0, field.center().y),
        kb.text.as_str(),
        &text_style,
    );
    if (inp.anim.t * 1.6).fract() < 0.55 {
        let x = if kb.text.is_empty() {
            field.min.x + 38.0
        } else {
            r.max.x + 8.0
        };
        p.fill(
            &Shape::rect(Rect::from_xywh(x, field.center().y - 34.0, 5.0, 68.0)),
            ink.acc,
        );
    }
    let mut count = Line::new();
    let _ = write!(count, "{} / {}", kb.text.chars().count(), keyboard::MAX_NAME_CHARS);
    p.text(
        vec2(field.max.x - 32.0, field.center().y),
        count.as_str(),
        &ink.style(ink.text, HELP_CAP, ink.label(), Align::Right),
    );

    // The focused key is the accent under its glass cap, which glides between keys, with its
    // letter dark and larger; the others are outlined, their letters in secondary ink.
    p.fill(&Shape::round_rect(key_cap(inp), KEY_R), ink.acc.with_alpha(KEY_FACE));
    let mut buf = [0u8; 4];
    for row in 0..keyboard::ROWS {
        let mut col = 0u8;
        while col < keyboard::COLS {
            let (first, span) = keyboard::key_span(row, col);
            let key = keyboard::key_at(row, first, kb.caps);
            let rect = key_cell(row, first, span);
            let focused = kb.row == row && keyboard::key_span(row, kb.col).0 == first;
            let shape = Shape::round_rect(rect, KEY_R);
            if !focused {
                p.stroke(&shape, ink.hair(), Stroke::rim_px(1.0));
            }
            let paint = if focused { on_accent(ink) } else { ink.muted() };
            match key {
                Key::Char(c) => {
                    let cap = if focused { 46.0 } else { 40.0 };
                    p.text(
                        rect.center(),
                        c.encode_utf8(&mut buf),
                        &ink.style(ink.display, cap, paint, Align::Center),
                    );
                }
                Key::Case if kb.caps => {
                    // Caps on: a lit dot and the words, so the state never rests on colour.
                    let style = ink.style(ink.text, KEY_WORD_CAP, ink.ink(), Align::Left);
                    let w = p.measure("Caps on", &style).width;
                    let x0 = rect.center().x - (w + 26.0) * 0.5;
                    p.fill(&Shape::circle(vec2(x0 + 8.0, rect.center().y), 8.0), ink.acc);
                    p.text(vec2(x0 + 26.0, rect.center().y), "Caps on", &style);
                }
                other => {
                    p.text(
                        rect.center(),
                        other.label(),
                        &ink.style(ink.text, KEY_WORD_CAP, paint, Align::Center),
                    );
                }
            }
            col = first + span;
        }
    }
}

fn remap_card(p: &mut Painter<'_>, inp: &DrawInput<'_>, ink: &Ink) {
    let cap = inp.ctl.remap();
    let mid = (CX0 + CX1) * 0.5;
    p.text(
        vec2(TX, ROWS_Y0 + 44.0),
        "Hold the new OSD button",
        &ink.style(ink.text, LABEL_CAP, ink.ink(), Align::Left),
    );
    let note = ink.style(ink.text, HINT_CAP, ink.label(), Align::Left);
    p.text(vec2(TX, ROWS_Y0 + 108.0), "View, Menu, L3, R3 or Guide,", &note);
    p.text(vec2(TX, ROWS_Y0 + 160.0), "or LB or RB with another button.", &note);
    p.text(
        vec2(TX, ROWS_Y0 + 212.0),
        "A, B, X and Y are ignored; the D-pad cannot be bound.",
        &note,
    );
    // No card and no second copy of the combination: the echo on the left shows it large.
    let prog = cap.progress(inp.now);
    // Aligned with the instructions above it, across the column.
    let bar = Rect::from_xywh(TX, ROWS_Y0 + 320.0, VX - TX, 14.0);
    // What is being held, beside the bar that times it (the echo shows it large).
    let cand = cap.candidate();
    if cand == 0 {
        p.text(vec2(bar.min.x, bar.min.y - 38.0), "Hold", &ink.section());
    } else {
        let mut held = Line::new();
        let _ = held.write_str("Holding ");
        remap::mask_label(cand, &mut held);
        let style = ink.style(ink.text, HELP_CAP, ink.ink(), Align::Left);
        p.text(vec2(bar.min.x, bar.min.y - 38.0), held.as_str(), &style);
    }
    p.fill(&Shape::round_rect(bar, 7.0), ink.quiet());
    if prog > 0.0 {
        // A plain fill: the hold reads by its length, with no bloom past the bar.
        p.fill(
            &Shape::round_rect(Rect::from_xywh(bar.min.x, bar.min.y, bar.width() * prog, 14.0), 7.0),
            ink.acc,
        );
    }
    if let Some(msg) = cap.message {
        p.text(
            vec2(mid, bar.max.y + 70.0),
            msg,
            &ink.style(ink.text, HELP_CAP, ink.pal.roles.caution, Align::Center),
        );
    }
    let mut cur = Line::new();
    let _ = cur.write_str("Current: ");
    remap::mask_label(inp.cfg.osd_toggle_mask, &mut cur);
    let _ = write!(cur, "   ·   {:.0} s left", cap.remaining(inp.now).ceil());
    p.text(
        vec2(TX, bar.max.y + 170.0),
        cur.as_str(),
        &ink.style(ink.text, HINT_CAP, ink.label(), Align::Left),
    );
}

/// A button the hint bar names, drawn from kit shapes (no glyph art): the D-pad as an open
/// cross, a shoulder button as a keycap pill with its letters, the View and Menu glyphs, and a
/// slash between two buttons that each do it ("View / Menu").
#[derive(Debug, Clone, Copy, PartialEq)]
enum Glyph {
    Dpad,
    Key(&'static str),
    View,
    Menu,
    Or,
}

/// One hint: the buttons it names (none for a plain instruction), then what they do.
type Hint = (&'static [Glyph], &'static str);

/// The hint bar's hints for `mode`. They name only buttons the menu really uses.
fn hints(mode: Mode) -> &'static [Hint] {
    match mode {
        Mode::Browse => &[
            (&[Glyph::Dpad], "Move \u{b7} adjust"),
            (&[Glyph::Key("LB"), Glyph::Key("RB")], "Tabs"),
            (&[Glyph::View, Glyph::Or, Glyph::Menu], "Close"),
        ],
        Mode::Keyboard => &[
            (&[Glyph::Key("RB")], "Type"),
            (&[Glyph::Key("LB")], "Delete"),
            (&[Glyph::Menu], "Done"),
            (&[Glyph::View], "Cancel"),
        ],
        Mode::Remap => &[(&[], "Hold 1 s"), (&[Glyph::Dpad], "Left cancels")],
    }
}

/// The first hint's left edge (board OSD+4 round 1): the hints read from the left of the bar.
const HINT_X0: f32 = TX + 22.0;
/// The D-pad's size, and its arms' width as a share of it.
const DPAD_SIZE: f32 = 52.0;
const DPAD_ARM: f32 = 0.36;
/// A keycap's height, and the space either side of its letters.
const KEYCAP_H: f32 = 66.0;
const KEYCAP_PAD: f32 = 23.0;
/// The View glyph: two rounded squares, the second this far right and down of the first.
const VIEW_SQUARE: Vec2 = vec2(28.0, 24.0);
const VIEW_OFFSET: Vec2 = vec2(14.0, 12.0);
const VIEW_R: f32 = 4.0;
/// The Menu glyph: three lines (length, spacing, width).
const MENU_W: f32 = 36.0;
const MENU_PITCH: f32 = 12.0;
const MENU_LINE: f32 = 4.0;
/// The slash between two buttons: its run across (it rises the hint cap).
const OR_W: f32 = 14.0;
/// Every outlined glyph's line.
const GLYPH_LINE: f32 = 3.0;
/// Spaces: between two keycaps, between two other glyphs, from a glyph to its word (the D-pad,
/// a keycap, the View and Menu glyphs), and between hints.
const KEYCAP_GAP: f32 = 10.0;
const GLYPH_GAP: f32 = 18.0;
const DPAD_TO_WORD: f32 = 16.0;
const KEYCAP_TO_WORD: f32 = 18.0;
const ICON_TO_WORD: f32 = 24.0;
const BETWEEN_HINTS: f32 = 56.0;

impl Glyph {
    /// Its width; a keycap's follows its letters (`key`: their style).
    fn width(self, fonts: &Fonts, key: &TextStyle) -> f32 {
        match self {
            Glyph::Dpad => DPAD_SIZE,
            Glyph::Key(letters) => fonts.measure(letters, key).width + 2.0 * KEYCAP_PAD,
            Glyph::View => VIEW_SQUARE.x + VIEW_OFFSET.x,
            Glyph::Menu => MENU_W,
            Glyph::Or => OR_W,
        }
    }

    /// The space after it: to `next`, the next glyph of the same hint, or to the hint's word.
    fn gap_to(self, next: Option<Glyph>) -> f32 {
        match (self, next) {
            (Glyph::Key(_), Some(Glyph::Key(_))) => KEYCAP_GAP,
            (_, Some(_)) => GLYPH_GAP,
            (Glyph::Dpad, None) => DPAD_TO_WORD,
            (Glyph::Key(_), None) => KEYCAP_TO_WORD,
            (Glyph::View | Glyph::Menu | Glyph::Or, None) => ICON_TO_WORD,
        }
    }
}

/// A piece of the hint bar: a glyph or a word.
#[derive(Debug, Clone, Copy, PartialEq)]
enum HintPiece {
    Glyph(Glyph),
    Word(&'static str),
}

/// The most pieces a hint bar holds (the browse and keyboard bars have 8).
const MAX_HINT_PIECES: usize = 10;

/// `hints` laid out from [`HINT_X0`]: each piece with its left edge, how many pieces there are,
/// and the right end. Words are measured in `text` and keycap letters in `strong`, at the hint
/// cap.
fn place_hints(
    fonts: &Fonts,
    text: FontId,
    strong: FontId,
    hints: &[Hint],
) -> ([(HintPiece, f32); MAX_HINT_PIECES], usize, f32) {
    let word = TextStyle::new(text, HINT_CAP);
    let key = TextStyle::new(strong, HINT_CAP);
    let mut out = [(HintPiece::Word(""), 0.0); MAX_HINT_PIECES];
    let mut n = 0;
    let mut x = HINT_X0;
    for (i, &(glyphs, what)) in hints.iter().enumerate() {
        if i > 0 {
            x += BETWEEN_HINTS;
        }
        for (j, &g) in glyphs.iter().enumerate() {
            if let Some(slot) = out.get_mut(n) {
                *slot = (HintPiece::Glyph(g), x);
                n += 1;
            }
            x += g.width(fonts, &key) + g.gap_to(glyphs.get(j + 1).copied());
        }
        if let Some(slot) = out.get_mut(n) {
            *slot = (HintPiece::Word(what), x);
            n += 1;
        }
        x += fonts.measure(what, &word).width;
    }
    (out, n, x)
}

/// The hint bar: each hint's button glyphs, then what they do, in hint ink at the hint cap.
fn hint_bar(p: &mut Painter<'_>, inp: &DrawInput<'_>, ink: &Ink) {
    let paint = ink.label();
    let word = ink.style(ink.text, HINT_CAP, paint, Align::Left);
    let key = ink.style(ink.strong, HINT_CAP, paint, Align::Center);
    let (pieces, n, _) = place_hints(p.fonts(), ink.text, ink.strong, hints(inp.ctl.mode()));
    for &(piece, x) in pieces.iter().take(n) {
        match piece {
            HintPiece::Word(w) => {
                p.text(vec2(x, HINT_Y), w, &word);
            }
            HintPiece::Glyph(g) => glyph(p, g, x, HINT_Y, paint, &key),
        }
    }
}

/// Draws `g` with its left edge at `x`, centred on `cy`; a keycap's letters are set in `key`.
fn glyph(p: &mut Painter<'_>, g: Glyph, x: f32, cy: f32, paint: Color, key: &TextStyle) {
    match g {
        Glyph::Dpad => {
            // The cross's outline, its line half a line inside the glyph's size: the centre stays
            // open.
            let c = vec2(x + DPAD_SIZE * 0.5, cy);
            let a = DPAD_SIZE * DPAD_ARM * 0.5 - GLYPH_LINE * 0.5;
            let l = DPAD_SIZE * 0.5 - GLYPH_LINE * 0.5;
            let points = [
                (-a, -l),
                (a, -l),
                (a, -a),
                (l, -a),
                (l, a),
                (a, a),
                (a, l),
                (-a, l),
                (-a, a),
                (-l, a),
                (-l, -a),
                (-a, -a),
            ]
            .map(|(dx, dy)| c + vec2(dx, dy));
            p.fill(
                &Shape::Polyline {
                    points: &points,
                    width: GLYPH_LINE,
                    closed: true,
                },
                paint,
            );
        }
        Glyph::Key(letters) => {
            let w = p.measure(letters, key).width + 2.0 * KEYCAP_PAD;
            let rect = Rect::from_xywh(x, cy - KEYCAP_H * 0.5, w, KEYCAP_H);
            p.stroke(
                &Shape::round_rect(rect, KEYCAP_H * 0.5),
                paint,
                Stroke::inner(GLYPH_LINE),
            );
            p.text(rect.center(), letters, key);
        }
        Glyph::View => {
            let y0 = cy - (VIEW_SQUARE.y + VIEW_OFFSET.y) * 0.5;
            for o in [vec2(0.0, 0.0), VIEW_OFFSET] {
                let r = Rect::from_xywh(x + o.x, y0 + o.y, VIEW_SQUARE.x, VIEW_SQUARE.y);
                p.stroke(&Shape::round_rect(r, VIEW_R), paint, Stroke::inner(GLYPH_LINE));
            }
        }
        Glyph::Or => {
            p.fill(
                &Shape::Line {
                    a: vec2(x, cy + HINT_CAP * 0.5),
                    b: vec2(x + OR_W, cy - HINT_CAP * 0.5),
                    width_a: GLYPH_LINE,
                    width_b: GLYPH_LINE,
                    cap: Cap::Butt,
                },
                paint,
            );
        }
        Glyph::Menu => {
            for k in [-1.0, 0.0, 1.0] {
                let y = cy + k * MENU_PITCH;
                p.fill(
                    &Shape::Line {
                        a: vec2(x, y),
                        b: vec2(x + MENU_W, y),
                        width_a: MENU_LINE,
                        width_b: MENU_LINE,
                        cap: Cap::Butt,
                    },
                    paint,
                );
            }
        }
    }
}

/// Hues (OKLCH degrees) whose light under the glass reads as a navy or violet box rather than
/// as light: at 20% over black a blue or violet accent turns slate. They fall back like red.
const NAVY_HUES: (f32, f32) = (250.0, 310.0);
/// Least chroma (OKLCH) the light inside the glass keeps, so a pale accent never turns grey.
const FIELD_CHROMA: f32 = 0.10;

/// The accent of last resort ([`DrawInput::fallback_accent`]): the Liquid Glass family's primary
/// from the tokens, or the tokens' default glass rim colour when the family is missing.
#[must_use]
pub fn fallback_accent(tokens: &fh6_kit::Tokens) -> Color {
    tokens
        .family("liquidGlass")
        .map_or(tokens.roles.rim_specular, |f| f.colors[0])
}

/// The OSD accent: the palette accent, else its primary, else `fallback` (sapphire), the first that has
/// colour, sits at least 25° of hue from the warning red (a red focus ring reads as an error)
/// and lies outside the blue-to-violet band ([`NAVY_HUES`]). Returns the fill colour and its
/// text-safe variant.
fn osd_accent(pal: &Palette, fallback: Color) -> (Color, Color) {
    let warn = pal.roles.warning.to_oklch().h;
    let ok = |c: Color| {
        let o = c.to_oklch();
        o.c > 0.04
            && fh6_kit::color::Oklch::hue_distance(o.h, warn) >= 25.0
            && !(NAVY_HUES.0..=NAVY_HUES.1).contains(&o.h.rem_euclid(360.0))
    };
    if ok(pal.accent) {
        (pal.accent, pal.accent_text)
    } else if ok(pal.primary) {
        (pal.primary, pal.primary_text)
    } else {
        (fallback, fallback)
    }
}

///  turning into  round the colour wheel (the shorter way), so the colours between stay
/// saturated: a straight blend of cyan and red passes through a muddy grey.
fn mix_hue(a: Color, b: Color, t: f32) -> Color {
    if t <= 0.0 {
        return a;
    }
    let (from, to) = (a.to_oklch(), b.to_oklch());
    let turn = (to.h - from.h + 540.0).rem_euclid(360.0) - 180.0;
    let mix = |x: f32, y: f32| x + (y - x) * t;
    let (r, g, bl) = fh6_kit::color::Oklch {
        l: mix(from.l, to.l),
        c: mix(from.c, to.c),
        h: (from.h + turn * t).rem_euclid(360.0),
    }
    .to_linear_rgb_clipped();
    Color::linear(r, g, bl, mix(a.a, b.a))
}

/// The accent as light inside the glass: the same hue and lightness with at least
/// [`FIELD_CHROMA`] (as much as the sRGB gamut allows).
fn field_colour(acc: Color) -> Color {
    let o = acc.to_oklch();
    if o.c >= FIELD_CHROMA {
        return acc;
    }
    let (r, g, b) = fh6_kit::color::Oklch { c: FIELD_CHROMA, ..o }.to_linear_rgb_clipped();
    Color::linear(r, g, b, acc.a)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fit::EveryRowFit;
    use crate::revs::RevsBackend as _;
    use fh6_clusters::placement;
    use fh6_core::ScrimStyle;

    #[test]
    fn thumbnails_fit_the_envelope_their_dash_draws_in() {
        let (view, env) = thumb_envelope(ClusterTheme::Gt7HoodPro);
        assert_eq!(view, View::Hood);
        assert_eq!(env.width(), 1760.0);
        let (view, env) = thumb_envelope(ClusterTheme::LiquidGlass);
        assert_eq!(view, View::Cockpit);
        assert_eq!(env.width(), 1440.0);
    }

    #[test]
    fn accent_avoids_the_warning_red() {
        let t = fh6_kit::Tokens::default();
        let red = Palette::custom(
            &t,
            Color::rgb_u32(0xFF1744),
            Color::rgb_u32(0xFF3030),
            Color::WHITE,
            None,
        );
        let sapphire = fallback_accent(&t);
        let (acc, _) = osd_accent(&red, sapphire);
        let h = acc.to_oklch().h;
        assert!(fh6_kit::color::Oklch::hue_distance(h, red.roles.warning.to_oklch().h) >= 25.0);
        let blue = Palette::custom(
            &t,
            Color::rgb_u32(0x38BDF8),
            Color::rgb_u32(0x7DD3FC),
            Color::WHITE,
            None,
        );
        assert_eq!(osd_accent(&blue, sapphire).0, blue.accent);
        // A navy or violet accent turns into a slate box under the glass: it falls back.
        for hex in [0x1E3A8A, 0x8B5CF6] {
            let deep = Palette::custom(&t, Color::rgb_u32(hex), Color::rgb_u32(hex), Color::WHITE, None);
            let h = osd_accent(&deep, sapphire).0.to_oklch().h.rem_euclid(360.0);
            assert!(!(NAVY_HUES.0..=NAVY_HUES.1).contains(&h), "{hex:06X} gives hue {h}");
        }
        // A pale accent keeps some colour as light inside the glass.
        assert!(field_colour(Color::rgb_u32(0x9AA89A)).to_oklch().c >= FIELD_CHROMA - 0.01);
    }

    #[test]
    fn the_default_height_marker_goes_left_only_without_room_on_its_right() {
        let limit = LIVE_ZONE_RIGHT - GUIDE_EDGE;
        assert_eq!(limit, 2260.0);
        let fits = limit - GUIDE_LEN;
        // Exactly 240 px of room is room: the marker runs right, its label ending at its outer end.
        assert_eq!(guide_span(300.0, fits, limit), (fits, limit, Align::Right));
        // One pixel less and it stands left of the cluster, its label starting at its outer end.
        assert_eq!(
            guide_span(300.0, fits + 1.0, limit),
            (300.0, 300.0 - GUIDE_LEN, Align::Left)
        );
    }

    #[test]
    fn geometry_stacks_rows_and_sections() {
        let cfg = AppConfig::default();
        let ctl = OsdController::new();
        let fit = crate::fit::ConfigOnlyFit;
        let rows = model::rows(Tab::Fit, ctl.ctx(&cfg, &fit));
        let (geo, total) = geometry(&rows, ctl.ctx(&cfg, &fit), 0);
        // The tab starts with the row itself, clear of the fade; a heading opens its own space.
        assert!(!geo[0].section && geo[0].top >= EDGE_FADE);
        let headed = rows
            .as_slice()
            .iter()
            .position(|r| *r == RowId::BlockerStyle)
            .expect("the blocker's rows");
        let above = geo[headed - 1];
        assert!(geo[headed].section && geo[headed].top >= above.top + above.h + SECTION_GAP);
        for w in geo[..rows.len()].windows(2) {
            assert!(w[1].top >= w[0].top + w[0].h);
        }
        assert!(total > ROWS_Y1 - ROWS_Y0, "the Fit tab scrolls");
        assert_eq!(Frame::new((3840, 2160)).ox, 0.0);
        assert!(
            (Frame::new((5120, 1440)).ox - 3840.0).abs() < 1.0,
            "32:9 shifts the panel right"
        );
    }

    #[test]
    fn every_scroll_shows_the_focused_row_its_heading_and_the_last_row_unfaded() {
        let cfg = AppConfig::default();
        let ctl = OsdController::new();
        let visible = ROWS_Y1 - ROWS_Y0;
        for tab in Tab::ALL {
            let ctx = ctl.ctx(&cfg, &EveryRowFit);
            let rows = model::rows(tab, ctx);
            let n = rows.len();
            for (fi, row) in rows.as_slice().iter().enumerate() {
                let (geo, total) = geometry(&rows, ctx, fi);
                let s = scroll_target(&geo[..n], fi, total);
                let g = geo[fi];
                let top = ROWS_Y0 + g.top - s;
                assert!(
                    (edge_fade(top, top + g.h) - 1.0).abs() < 1e-3,
                    "{row:?} in full view at scroll {s}"
                );
                if g.section {
                    let y = top - g.gap - 30.0;
                    assert!(edge_fade(y - 18.0, y + 18.0) > 0.99, "{row:?}'s heading shows");
                }
                if fi + 1 == n {
                    assert!(s <= (total - visible + EDGE_FADE).max(0.0) + 0.5, "{tab:?} ends at {s}");
                }
            }
        }
    }

    #[test]
    fn the_light_under_the_focused_row_rises_evenly() {
        // Board Fewer presses r1, 4d: a jump in its slope draws a line across the glass.
        let slope = |w: &[(f32, f32)]| (w[1].1 - w[0].1) / (w[1].0 - w[0].0);
        let slopes: Vec<f32> = INNER_RISE.windows(2).map(slope).collect();
        assert_eq!(
            (INNER_RISE[0], INNER_RISE[INNER_RISE.len() - 1]),
            ((0.0, 0.0), (1.0, 1.0))
        );
        for w in slopes.windows(2) {
            assert!(w[1] >= w[0] && w[1] - w[0] < 0.8, "slopes {slopes:?}");
        }
    }

    #[test]
    fn a_paused_game_shows_a_demo_drive() {
        // Board Fewer presses r1, 4g: nobody asked for a dyno.
        let car = crate::revs::FixedRevs::car("2021 Porsche 911 GT3", 950.0, 9000.0, None);
        assert_eq!(
            paused_words(&car.view()),
            "Game paused \u{b7} demo drive with this car's revs"
        );
        for revs in [revs::RevsView::NoCar, revs::RevsView::Hidden] {
            assert_eq!(paused_words(&revs), "Game paused \u{b7} demo drive");
        }
    }

    #[test]
    fn the_header_leaves_the_name_to_the_cluster_card() {
        // Board Fewer presses r1, 4a: one name, one place.
        let (cfg, fit) = (AppConfig::default(), EveryRowFit);
        let mut ctl = OsdController::new();
        ctl.open(&cfg, View::Cockpit);
        for tab in Tab::ALL {
            for row in model::rows(tab, ctl.ctx(&cfg, &fit)).as_slice() {
                assert!(ctl.focus_row(tab, *row, &cfg, &fit));
                assert_eq!(card_names_live(&ctl, &cfg, &fit), *row == RowId::Cluster, "{row:?}");
            }
        }
        // The live view shows the dash of the car's profile, not the one on the card.
        assert!(ctl.focus_row(Tab::Cluster, RowId::Cluster, &cfg, &fit));
        let picked = model::theme_for_view(&cfg, View::Cockpit);
        ctl.edit.live_dash = Some(model::theme_step(picked, 1));
        assert!(!card_names_live(&ctl, &cfg, &fit));
        ctl.edit.live_dash = Some(picked);
        assert!(card_names_live(&ctl, &cfg, &fit));
        // The keyboard covers the card.
        ctl.start_keyboard(&cfg);
        assert!(!card_names_live(&ctl, &cfg, &fit));
    }

    #[test]
    fn the_middle_dash_is_named_under_its_card() {
        // Board Fewer presses r1, 4a: as large as the focused row's words, and smaller only for a
        // name wider than its card, down to 40 px.
        let (fonts, _, strong) = shipped_fonts_and_strong();
        let full = TextStyle::new(strong, FOCUS_CAP);
        for e in &fh6_clusters::catalog::CATALOG {
            let width = fonts.measure(e.display, &full).width;
            let cap = card_name_cap(width);
            assert!((40.0..=FOCUS_CAP).contains(&cap), "{} at {cap}", e.display);
            let set = width * cap / FOCUS_CAP;
            assert!(set <= CENTRE_W + 0.5 || cap == 40.0, "{} is {set} px", e.display);
            assert!(
                cap == FOCUS_CAP || width > CENTRE_W,
                "{} is smaller than it need be",
                e.display
            );
        }
    }

    #[test]
    fn text_hides_only_while_a_platter_rim_crosses_it() {
        let platter = Rect::from_points(vec2(0.0, 500.0), vec2(100.0, 664.0));
        // The focused row's text, 30 px inside, and the neighbours' past the clear space.
        assert!((rim_clear(530.0, 634.0, platter) - 1.0).abs() < 1e-6);
        assert!((rim_clear(746.0, 850.0, platter) - 1.0).abs() < 1e-6);
        assert!((rim_clear(300.0, 418.0, platter) - 1.0).abs() < 1e-6);
        // Crossed by a rim, or just outside it where the rim's ghost reaches: hidden.
        assert!(rim_clear(450.0, 560.0, platter) < 1e-6);
        assert!(rim_clear(600.0, 700.0, platter) < 1e-6);
        assert!(rim_clear(668.0, 760.0, platter) < 0.05);
        // Continuous through the crossing.
        let mut last = rim_clear(700.0, 800.0, platter);
        for step in 1..=200 {
            let lo = 700.0 - step as f32;
            let k = rim_clear(lo, lo + 100.0, platter);
            assert!((k - last).abs() < 0.2, "no jump at lo = {lo}: {last} to {k}");
            last = k;
        }
    }

    #[test]
    fn the_echo_lifts_over_the_driving_position_on_the_camera_rows_only() {
        let cfg = AppConfig::default();
        assert!(
            (DEFAULT_SEAT_MM - cfg.driver_seat_height_m * 1000.0).abs() < 1e-3,
            "the default eye's ring follows AppConfig"
        );
        let fit = crate::fit::ConfigOnlyFit;
        let fonts = Fonts::new().expect("embedded font loads");
        let frame = Frame::new((3840, 2160));
        let mut ctl = OsdController::new();
        ctl.open(&cfg, View::Cockpit);
        for (row, lifted) in [
            (RowId::FovCockpit, true),
            (RowId::FovHood, true),
            (RowId::FovChase, true),
            (RowId::SeatHeight, true),
            (RowId::WheelOffset, true),
            (RowId::ClusterHeight, false),
        ] {
            let mut tabs = Tab::ALL.into_iter();
            assert!(
                tabs.any(|tab| ctl.focus_row(tab, row, &cfg, &fit)),
                "no tab lists {row:?}"
            );
            let lift = targets(&ctl, &cfg, &fit, &fonts, frame).echo_lift;
            assert_eq!(lift, if lifted { 1.0 } else { 0.0 }, "{row:?}");
        }
        // The lifted echo's lowest mark (its value, 84 px caps on a cap middle at 860, with
        // descenders a quarter of the cap under the baseline) stays clear of the view.
        let echo_bottom = 860.0 + 42.0 + 21.0 - ECHO_LIFT;
        assert!(
            echo_bottom < DRIVE_TOP - 80.0,
            "drive.rs keeps the fan's tip within 80 px of the top"
        );
    }

    #[test]
    fn the_driving_position_keeps_clear_of_a_raised_cluster_or_fades_out() {
        let cfg = AppConfig::default();
        let tokens = fh6_kit::Tokens::default();
        let frame = Frame::new((3840, 2160));
        // At the default anchor, height and scale it is drawn whole; with the seat lowest it
        // hangs 55 px lower and shrinks a little to keep its clearance.
        let layout = |theme, cfg: &AppConfig| placement::layout(theme, cfg, &tokens, View::Cockpit, (3840, 2160));
        let base = layout(ClusterTheme::BoschDdu, &cfg);
        assert_eq!(drive_fit(&base, frame, seat_mm(&cfg)), (1.0, 1.0));
        let (low, fade) = drive_fit(&base, frame, model::SEAT.min);
        assert!(low > 0.95 && fade == 1.0, "{low} {fade}");
        // The worst case the rows allow: the seat lowest, the cluster raised to the top of its
        // range and enlarged. It either keeps DRIVE_CLEAR above the envelope or is hidden.
        for (lift, scale) in [(120, 1.2), (240, 1.4), (240, 1.0), (60, 1.4)] {
            let raised = AppConfig {
                cockpit_anchor_y: cfg.cockpit_anchor_y - lift,
                ..cfg.clone()
            };
            let mut live = layout(ClusterTheme::BoschDdu, &raised);
            live.scale *= scale;
            let (s, fade) = drive_fit(&live, frame, model::SEAT.min);
            let cluster_top = live.to_target(vec2(0.0, live.envelope.min.y)).y;
            let bottom = DRIVE_TOP + drive::bottom_at(model::SEAT.min) * s;
            assert!(
                fade < 1e-3 || bottom <= cluster_top - DRIVE_CLEAR + 0.5,
                "lift {lift}, scale {scale}: view bottom {bottom}, cluster top {cluster_top}"
            );
            assert!(
                s >= DRIVE_MIN_SCALE || fade < 1.0,
                "it never shows below the smallest scale"
            );
        }
    }

    /// What the light's front edge still has to go to a row when the focus leaves it, as a share of
    /// its way there, at its worst while `dir` is held through the Fit tab.
    fn way_left_in_a_hold(dir: u16, fps: u32) -> f32 {
        let fonts = Fonts::new().expect("embedded font loads");
        let mut cfg = AppConfig::default();
        let (mut fit, frame) = (crate::fit::ConfigOnlyFit, Frame::new((3840, 2160)));
        let mut ctl = OsdController::new();
        ctl.open(&cfg, View::Cockpit);
        let rows = model::rows(Tab::Fit, ctl.ctx(&cfg, &fit));
        let from = if dir == crate::nav::DOWN { 0 } else { rows.len() - 1 };
        assert!(ctl.focus_row(Tab::Fit, rows.as_slice()[from], &cfg, &fit));
        let mut anim = OsdAnim::new(&fh6_kit::Tokens::default());
        anim.reset(1920.0);
        let front = |t: &AnimTargets| {
            if dir == crate::nav::DOWN {
                t.focus_bot
            } else {
                t.focus_top
            }
        };
        let mut last = targets(&ctl, &cfg, &fit, &fonts, frame);
        anim.settle(&last);
        let (mut way, mut worst) = (f32::INFINITY, 0.0f32);
        for i in 0..fps * 3 {
            let input = crate::nav::NavInput {
                held: dir,
                pressed: if i == 0 { dir } else { 0 },
                now: std::time::Duration::from_secs(1) * i / fps,
                ..crate::nav::NavInput::default()
            };
            ctl.step(&input, &mut cfg, &mut fit, &mut crate::revs::NoRevs);
            let to = targets(&ctl, &cfg, &fit, &fonts, frame);
            if front(&to) != front(&last) {
                let at = if dir == crate::nav::DOWN {
                    anim.focus_bot.value()
                } else {
                    anim.focus_top.value()
                };
                worst = worst.max((front(&last) - at).abs() / way);
                way = (front(&to) - front(&last)).abs();
            }
            anim.update(&to, 1.0 / fps as f32);
            last = to;
        }
        worst
    }

    #[test]
    fn the_light_reaches_a_held_row_before_the_focus_leaves_it() {
        for (dir, fps) in [
            (crate::nav::DOWN, 60),
            (crate::nav::DOWN, 120),
            (crate::nav::UP, 60),
            (crate::nav::UP, 120),
        ] {
            let left = way_left_in_a_hold(dir, fps);
            assert!(left <= 0.1, "button {dir}, {fps} fps: {left} of the way left");
        }
    }

    /// The motion of an OSD that is fully open, with the echo lifted by `echo_lift` (0 or 1).
    fn open_anim(echo_lift: f32) -> OsdAnim {
        let mut anim = OsdAnim::new(&fh6_kit::Tokens::default());
        anim.reset(1920.0);
        anim.settle(&AnimTargets {
            echo_lift,
            ..AnimTargets::default()
        });
        anim
    }

    #[test]
    fn the_pools_lie_under_the_cluster_the_echo_the_driving_position_and_the_column() {
        let frame = Frame::new((3840, 2160));
        let layout = Layout::centered(vec2(1150.0, 1835.0), 1.0, (3840, 2160));
        let cx = frame.live_centre_x();
        let alpha = |pools: &Pools, at: Vec2| Pool::combined_alpha(pools.as_slice(), at);

        // A plain row: the cluster's pool, the echo's and the column's.
        let rest = pools(&open_anim(0.0), frame, &layout, &AppConfig::default(), None);
        assert_eq!(rest.as_slice().len(), 3);
        assert!(
            (alpha(&rest, vec2(1150.0, 1825.0)) - LIVE_SCRIM).abs() < 0.01,
            "behind the cluster"
        );
        assert!(
            (alpha(&rest, vec2(cx, 880.0)) - ECHO_SCRIM).abs() < 0.01,
            "behind the echo"
        );
        // The column's pool is at its core down the middle of the rows. The labels start and the
        // values end inside its feather, where more than half of it is left.
        let (mid_x, mid_y) = ((TX + VX) * 0.5, (ROWS_Y0 + ROWS_Y1) * 0.5);
        assert!(
            (alpha(&rest, vec2(mid_x, mid_y)) - POOL_ALPHA).abs() < 0.01,
            "behind the rows"
        );
        assert!(
            alpha(&rest, vec2(TX, mid_y)) > POOL_ALPHA * 0.5,
            "behind the labels' edge"
        );
        assert!(
            alpha(&rest, vec2(VX, mid_y)) > POOL_ALPHA * 0.5,
            "behind the values' edge"
        );
        assert!(
            alpha(&rest, vec2(mid_x, HINT_Y)) > POOL_ALPHA * 0.85,
            "behind the hint bar"
        );
        assert_eq!(alpha(&rest, vec2(160.0, 196.0)), 0.0, "the header has no pool");

        // A camera row: the echo's pool rises with it and one comes up under the driving position.
        let lifted = pools(&open_anim(1.0), frame, &layout, &AppConfig::default(), None);
        assert_eq!(lifted.as_slice().len(), 4);
        assert!((alpha(&lifted, vec2(cx, 880.0 - ECHO_LIFT)) - ECHO_SCRIM).abs() < 0.01);
        let view_centre = vec2(cx, DRIVE_TOP + drive::VIEW.y * 0.5);
        assert!(
            alpha(&lifted, view_centre) >= ECHO_SCRIM - 0.01,
            "under the driving position"
        );

        // While the real dash blocker stands under the cluster, the cluster has no pool.
        let cfg = AppConfig {
            oem_gauge_shapes: fh6_core::Stencil::reference_plate(),
            ..AppConfig::default()
        };
        let tokens = fh6_kit::Tokens::default();
        let cover =
            |cfg: &AppConfig| placement::scrim(ClusterTheme::BoschDdu, cfg, &tokens, View::Cockpit, (3840, 2160));
        let plate = cover(&cfg);
        let blocked = pools(&open_anim(0.0), frame, &layout, &cfg, Some(&plate));
        assert_eq!(blocked.as_slice().len(), 2);
        assert!(alpha(&blocked, vec2(1150.0, 1825.0)) < 0.01);

        // The soft shadow is a pool itself: all of them fit, a raised cluster's among them.
        let cfg = AppConfig {
            oem_dash_style: fh6_core::ScrimStyle::SoftShadow,
            ..AppConfig::default()
        };
        let soft = cover(&cfg);
        let covered = pools(&open_anim(1.0), frame, &layout, &cfg, Some(&soft));
        assert_eq!(covered.as_slice().len(), 4);
        assert!(covered.as_slice().len() <= fh6_kit::MAX_POOLS);
        assert!(
            alpha(&covered, vec2(1150.0, 1825.0)) > 0.999,
            "opaque behind the cluster"
        );
        assert!(
            (alpha(&covered, vec2(mid_x, mid_y)) - POOL_ALPHA).abs() < 0.01,
            "and the rows keep theirs"
        );

        // On the first frame of the open the pools show nothing yet, and `NONE` has none at all.
        let mut opening = OsdAnim::new(&fh6_kit::Tokens::default());
        opening.reset(1920.0);
        let first = pools(&opening, frame, &layout, &AppConfig::default(), None);
        assert!(first.as_slice().iter().all(|pool| !pool.is_visible()));
        assert!(Pools::NONE.as_slice().is_empty());
    }

    #[test]
    fn the_pools_follow_the_frame_like_the_panel_they_lie_under() {
        let anim = open_anim(0.0);
        let column = |frame: Frame| {
            let layout = Layout::centered(vec2(0.0, 0.0), frame.k, frame.size);
            match pools(&anim, frame, &layout, &AppConfig::default(), None)
                .as_slice()
                .last()
                .copied()
            {
                Some(Pool::RoundRect { rect, sigma, .. }) => (rect, sigma),
                other => panic!("the column's pool is the last one: {other:?}"),
            }
        };
        let (at_4k, sigma_4k) = column(Frame::new((3840, 2160)));
        assert_eq!(at_4k.min, vec2(PANEL.min.x + 60.0, PANEL.min.y + 40.0));
        assert_eq!(at_4k.max, vec2(PANEL.max.x - 60.0, PANEL.max.y - 40.0));
        assert_eq!(sigma_4k, POOL_SIGMA);
        // Half the size at 1080p, sigma included.
        let (at_1080, sigma_1080) = column(Frame::new((1920, 1080)));
        assert!((at_1080.min - at_4k.min * 0.5).length() < 1e-3);
        assert!((at_1080.max - at_4k.max * 0.5).length() < 1e-3);
        assert!((sigma_1080 - POOL_SIGMA * 0.5).abs() < 1e-4);
        // On a 32:9 screen the panel sits right, and its pool with it.
        let wide = Frame::new((5120, 1440));
        let (at_wide, _) = column(wide);
        assert!((at_wide.min.x - (PANEL.min.x + 60.0 + wide.ox) * wide.k).abs() < 1e-2);
    }

    /// The OSD's text face as it ships (Titillium Web, `assets/fonts`), set as the text role.
    fn shipped_fonts() -> (Fonts, FontId) {
        let mut fonts = Fonts::new().expect("embedded font loads");
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/fonts/titillium-web/TitilliumWeb-Regular.ttf"
        );
        let bytes = std::fs::read(path).expect("Titillium Web is in assets/fonts");
        let id = fonts.load(bytes, Some(400)).expect("Titillium Web loads");
        fonts.set_role(FontRole::Text, id);
        (fonts, id)
    }

    #[test]
    fn the_tabs_fit_at_the_ten_foot_floor_with_clear_gaps() {
        let (fonts, _) = shipped_fonts();
        let (centres, widths, cap) = tab_slots(&fonts);
        assert!(cap >= 34.0, "tab cap {cap}");
        let last = Tab::ALL.len() - 1;
        for i in 0..last {
            let gap = (centres[i + 1] - widths[i + 1] * 0.5) - (centres[i] + widths[i] * 0.5);
            assert!(gap >= 2.0 * TAB_FILL_PAD, "gap {gap} after tab {i}");
        }
        assert!(centres[0] - widths[0] * 0.5 >= TX - 0.5);
        assert!(centres[last] + widths[last] * 0.5 <= CX1 - 28.0 + 0.5);
    }

    /// The shipped text face and its SemiBold, which the OSD sets keycap letters, the face
    /// buttons' letters and the focused row's help line in.
    fn shipped_fonts_and_strong() -> (Fonts, FontId, FontId) {
        let (mut fonts, text) = shipped_fonts();
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/fonts/titillium-web/TitilliumWeb-SemiBold.ttf"
        );
        let bytes = std::fs::read(path).expect("Titillium Web SemiBold is in assets/fonts");
        let strong = fonts.load(bytes, Some(600)).expect("Titillium Web SemiBold loads");
        (fonts, text, strong)
    }

    #[test]
    fn the_hint_bar_reads_from_the_left_in_glyphs_and_fits_the_glass() {
        let (fonts, text, strong) = shipped_fonts_and_strong();
        // Text and glyphs keep 52 px inside the bar's outline at both ends; a keycap keeps
        // 14 px round its letters and stays inside the bar.
        const {
            assert!(HINT_X0 >= GLASS_X0 + 52.0);
            assert!(KEYCAP_H >= HINT_CAP + 2.0 * 14.0 && KEYCAP_H < HINT_H);
        }
        for mode in [Mode::Browse, Mode::Keyboard, Mode::Remap] {
            let hints = hints(mode);
            let (pieces, n, end) = place_hints(&fonts, text, strong, hints);
            let expected: usize = hints.iter().map(|(g, _)| g.len() + 1).sum();
            assert_eq!(n, expected, "{mode:?}: every glyph and word is placed");
            assert!(end <= GLASS_X1 - 52.0, "{mode:?} ends at {end}");
            assert_eq!(pieces[0].1, HINT_X0);
            // Left to right, never overlapping.
            assert!(pieces[..n].windows(2).all(|w| w[0].1 < w[1].1), "{mode:?}");
            // Buttons are glyphs: no word names a button.
            for (piece, _) in &pieces[..n] {
                if let HintPiece::Word(w) = piece {
                    for name in ["D-PAD", "D-pad", "LB", "RB", "VIEW", "MENU"] {
                        assert!(!w.contains(name), "{mode:?}: \"{w}\" names {name}");
                    }
                }
            }
        }
        // The browse bar as on the board: the D-pad, its words 16 px after it, and each keycap
        // 23 px either side of its letters at the hint cap.
        let (pieces, _, _) = place_hints(&fonts, text, strong, hints(Mode::Browse));
        assert_eq!(pieces[0].0, HintPiece::Glyph(Glyph::Dpad));
        assert_eq!(
            pieces[1],
            (
                HintPiece::Word("Move \u{b7} adjust"),
                HINT_X0 + DPAD_SIZE + DPAD_TO_WORD
            )
        );
        let key = TextStyle::new(strong, HINT_CAP);
        let lb = fonts.measure("LB", &key).width + 2.0 * KEYCAP_PAD;
        assert!((pieces[3].1 - pieces[2].1 - (lb + KEYCAP_GAP)).abs() < 1e-3);
        // View or Menu closes: a slash between them says either (the cold read of 2026-12-16).
        let glyphs: Vec<HintPiece> = pieces[5..8].iter().map(|(g, _)| *g).collect();
        assert_eq!(
            glyphs,
            [Glyph::View, Glyph::Or, Glyph::Menu].map(HintPiece::Glyph).to_vec()
        );
        assert!((pieces[7].1 - pieces[6].1 - (OR_W + GLYPH_GAP)).abs() < 1e-3);
    }

    #[test]
    fn the_face_buttons_row_holds_its_line_and_fits_the_column() {
        let (fonts, text, strong) = shipped_fonts_and_strong();
        // Its label and its line of rings sit 36 px inside the row, so inside the platter too.
        const {
            assert!(FACE_LABEL_Y - FOCUS_CAP * 0.5 >= 36.0);
            assert!(FACE_LINE_Y + FACE_RING_R + 36.0 <= FACE_ROW_H);
            assert!(FACE_LINE_Y - FACE_RING_R > FACE_LABEL_Y + FOCUS_CAP * 0.5 + 12.0);
        }
        let place = row_place(RowId::FaceButtons, RowKind::Info, true, false);
        assert_eq!((place.label, place.track), (FACE_LABEL_Y, FACE_LINE_Y));
        assert_eq!(row_height(RowId::FaceButtons, RowKind::Info, false, false), FACE_ROW_H);
        assert_eq!(row_height(RowId::FactorySwatches, RowKind::Info, false, false), 148.0);
        // The line of four rings and their words fits the column.
        let word = TextStyle::new(text, HINT_CAP);
        let letter = TextStyle::new(strong, HINT_CAP);
        let mut x = TX;
        for (button, does) in FACE_BUTTONS {
            assert!(fonts.measure(button, &letter).width < 2.0 * (FACE_RING_R - FACE_RING_LINE) - 8.0);
            x += 2.0 * FACE_RING_R + FACE_WORD_GAP + fonts.measure(does, &word).width + FACE_NEXT_GAP;
        }
        assert!(x - FACE_NEXT_GAP <= VX, "the line ends at {x}");
        // Every Controls row, the gearbox row included, comes into full view when focused.
        let cfg = AppConfig::default();
        let ctl = OsdController::new();
        let fit = crate::fit::ConfigOnlyFit;
        let rows = model::rows(Tab::Controls, ctl.ctx(&cfg, &fit));
        assert!(rows.as_slice().contains(&RowId::FaceButtons));
        for fi in 0..rows.len() {
            let (geo, total) = geometry(&rows, ctl.ctx(&cfg, &fit), fi);
            let s = scroll_target(&geo[..rows.len()], fi, total);
            let top = ROWS_Y0 + geo[fi].top - s;
            assert!(
                (edge_fade(top, top + geo[fi].h) - 1.0).abs() < 1e-3,
                "row {fi} at scroll {s}"
            );
        }
    }

    #[test]
    fn every_row_and_help_line_fits_the_column_at_ten_foot_sizes() {
        let (fonts, text, strong) = shipped_fonts_and_strong();
        let ctl = OsdController::new();
        let (mut roll, mut fit) = (AppConfig::default(), EveryRowFit);
        let focus = TextStyle::new(text, FOCUS_CAP);
        // The help line is set in SemiBold (help_style).
        let help = TextStyle::new(strong, HELP_CAP);
        // SemiBold is a little wider than the regular face the test measures with.
        let tag_style = TextStyle::new(text, TAG_CAP);
        let unfocused = TextStyle::new(text, LABEL_CAP);
        let mut overridden = ctl.edit.clone();
        overridden.profile_override = true;
        // The current car's rows in each state: learned in Auto, Manual, not yet learned (the
        // longest values), and before a car.
        let mut learned = crate::revs::FixedRevs::car("2023 Porsche 911 GT3 RS", 950.0, 9000.0, Some((9000.0, 8900.0)));
        let mut manual = learned;
        manual.apply(crate::revs::RevsEdit::Mode(crate::revs::RevsMode::Manual));
        let unlearned = crate::revs::FixedRevs::car("2025 BMW M4 CS", 800.0, 17_600.0, None);
        learned.apply(crate::revs::RevsEdit::ShiftLights(false));
        // Relearn and Re-roll after a press, when Left brings the last ones back.
        let mut forgotten = manual;
        forgotten.apply(crate::revs::RevsEdit::Relearn);
        let mut rolled = ctl.edit.clone();
        model::adjust(RowId::Reroll, 1, 1, &mut roll, &mut rolled, &mut fit);
        let mut edits = vec![ctl.edit.clone(), overridden, rolled];
        for revs in [learned, manual, unlearned, forgotten, crate::revs::FixedRevs::no_car()] {
            let mut e = ctl.edit.clone();
            e.revs = revs.view;
            edits.push(e);
        }
        // The Limiter light's value and help line follow its style, and the help line the dash.
        for style in fh6_core::LimiterStyle::ALL {
            let line = model::limiter_help(false, style);
            assert!(fonts.measure(line, &help).width <= VX - TX, "\"{line}\" is too wide");
        }
        // The cover's strength: a help line for each value, cover and kind of dash.
        for cockpit_hud_style in [ClusterTheme::LiquidGlass, ClusterTheme::WindshieldHud] {
            for (oem_dash_style, oem_dash_opaque_pct) in
                ScrimStyle::ALL.into_iter().flat_map(|s| [0, 50, 100].map(|p| (s, p)))
            {
                let cfg = AppConfig {
                    cockpit_hud_style,
                    oem_dash_style,
                    oem_dash_opaque_pct,
                    ..AppConfig::default()
                };
                let line = crate::fit::strength_help(&cfg).unwrap_or_default();
                assert!(fonts.measure(line, &help).width <= VX - TX, "\"{line}\" is too wide");
            }
        }
        let mut configs = fh6_core::LimiterStyle::ALL
            .map(|limiter_style| AppConfig {
                limiter_style,
                ..AppConfig::default()
            })
            .to_vec();
        // Face light: a help line for each choice, on a dash that has the row.
        configs.extend(fh6_core::FaceLight::ALL.map(|face_light| AppConfig {
            cockpit_hud_style: ClusterTheme::T50Floodlit,
            face_light,
            ..AppConfig::default()
        }));
        // Every cover, with a random palette and with colours of your own: each shows its own rows.
        for color_mode in [fh6_core::ColorMode::Random, fh6_core::ColorMode::Custom] {
            configs.extend(ScrimStyle::ALL.map(|oem_dash_style| AppConfig {
                color_mode,
                oem_dash_style,
                ..AppConfig::default()
            }));
        }
        let mut help_line = Line::new();
        for (cfg, edit) in configs.iter().flat_map(|c| edits.iter().map(move |e| (c, e))) {
            let ctx = Ctx { cfg, edit, fit: &fit };
            for tab in Tab::ALL {
                for row in model::rows(tab, ctx).as_slice() {
                    let label = fonts.measure(model::label(*row, &fit), &focus).width;
                    let mut text_value = Line::new();
                    model::format_value(*row, ctx, &mut text_value);
                    let value = fonts.measure(text_value.as_str(), &focus).width;
                    // A source tag always fits beside the unfocused value; focused, the larger
                    // value may leave it out (its help line names the source).
                    if let Some(t) = model::tag(*row, ctx) {
                        let tag = fonts.measure(t, &tag_style).width * 1.05 + TAG_GAP;
                        let quiet_label = fonts.measure(model::label(*row, &fit), &unfocused).width;
                        let quiet_value = fonts.measure(text_value.as_str(), &unfocused).width;
                        let room = (VX - TX) - (quiet_label + LABEL_GAP + tag + quiet_value);
                        assert!(room >= 0.0, "{row:?} with its tag: {} px short", -room);
                    }
                    let tag = 0.0;
                    // What sits right of the value: both chevrons or a switch. Unfocused, the
                    // Cluster row reads as a choice; focused it is its card.
                    let extra = match (model::kind(*row, ctx), model::arrows(*row, ctx)) {
                        (RowKind::Toggle, _) => 96.0 + 24.0,
                        (_, (true, true)) => 2.0 * 36.0 + 18.0,
                        (_, (false, false)) => 0.0,
                        _ => 36.0,
                    };
                    let room = (VX - TX) - (label + 48.0 + tag + value + extra);
                    assert!(room >= 0.0, "{tab:?} {row:?} ({:?}): {} px short", edit.revs, -room);
                    if model::help_line(*row, ctx, &mut help_line) {
                        let w = fonts.measure(help_line.as_str(), &help).width;
                        assert!(w <= VX - TX, "{row:?} help \"{}\" is {w} px", help_line.as_str());
                    }
                }
            }
        }
    }

    #[test]
    fn the_fit_row_fits_the_column_in_every_state() {
        // On the screen its value ran into its name (2026-12-22): the test above knows it at rest only.
        let (fonts, text, strong) = shipped_fonts_and_strong();
        let (cfg, edit) = (AppConfig::default(), OsdController::new().edit);
        let focus = TextStyle::new(text, FOCUS_CAP);
        let label = fonts.measure("Fit factory dash", &focus).width;
        let (mut value, mut help) = (Line::new(), Line::new());
        for status in crate::fit::LearnStatus::ALL {
            let fit = crate::fit::LearnFit(status);
            let ctx = Ctx {
                cfg: &cfg,
                edit: &edit,
                fit: &fit,
            };
            value.clear();
            model::format_value(RowId::LearnGauges, ctx, &mut value);
            let room = (VX - TX) - (label + 48.0 + fonts.measure(value.as_str(), &focus).width + 36.0);
            assert!(room >= 0.0, "\"{}\" is {} px too wide", value.as_str(), -room);
            assert!(model::help_line(RowId::LearnGauges, ctx, &mut help), "{status:?}");
            let w = fonts.measure(help.as_str(), &TextStyle::new(strong, HELP_CAP)).width;
            assert!(w > 0.0 && w <= VX - TX, "\"{}\" is {w} px", help.as_str());
        }
    }

    #[test]
    fn the_unfocused_cluster_row_fits_every_dash_name_and_count() {
        let (fonts, text) = shipped_fonts();
        let label = fonts.measure("Cluster", &TextStyle::new(text, LABEL_CAP)).width;
        let value_style = TextStyle::new(text, VALUE_CAP);
        let ctl = OsdController::new();
        let fit = crate::fit::ConfigOnlyFit;
        for e in &fh6_clusters::catalog::CATALOG {
            let cfg = AppConfig {
                cockpit_hud_style: e.theme,
                ..AppConfig::default()
            };
            let mut value = Line::new();
            model::format_value(RowId::Cluster, ctl.ctx(&cfg, &fit), &mut value);
            assert!(value.as_str().starts_with(e.display), "{}", value.as_str());
            let w = fonts.measure(value.as_str(), &value_style).width;
            let room = (VX - TX) - (label + 48.0 + w + 2.0 * 36.0 + 18.0);
            assert!(room >= 0.0, "{}: {} px short", value.as_str(), -room);
        }
    }

    #[test]
    fn the_focused_cluster_row_is_its_card_and_unfocused_one_line() {
        let cfg = AppConfig::default();
        let mut ctl = OsdController::new();
        let fit = crate::fit::ConfigOnlyFit;
        assert!(ctl.focus_row(Tab::Cluster, RowId::Cluster, &cfg, &fit));
        let rows = model::rows(Tab::Cluster, ctl.ctx(&cfg, &fit));
        let at = rows
            .as_slice()
            .iter()
            .position(|r| *r == RowId::Cluster)
            .expect("a Cluster row");
        let (geo, total) = geometry(&rows, ctl.ctx(&cfg, &fit), at);
        assert_eq!(geo[at].h, CARD_H);
        assert_eq!(geo[at].gap, FOCUS_GAP);
        // The card, with the clear space it keeps, fits the viewport and scrolls into full view.
        const { assert!(CARD_H + 2.0 * (FOCUS_GAP + EDGE_FADE) <= ROWS_Y1 - ROWS_Y0) };
        let s = scroll_target(&geo[..rows.len()], at, total);
        let top = ROWS_Y0 + geo[at].top - s;
        assert!((edge_fade(top, top + CARD_H) - 1.0).abs() < 1e-3);
        // Unfocused it is an ordinary one-line row.
        let (geo, _) = geometry(&rows, ctl.ctx(&cfg, &fit), 0);
        assert_eq!(geo[at].h, 140.0);
        assert_eq!(row_place(RowId::Cluster, RowKind::Carousel, false, false).label, 70.0);
    }

    #[test]
    fn the_cluster_card_keeps_its_parts_apart_and_inside_the_platter() {
        // Every part is a constant, so this is checked when the tests build.
        const MID: f32 = (CX0 + CX1) * 0.5;
        const INSET: f32 = 52.0;
        const SIDE_TOP: f32 = CENTRE_Y - SIDE_RISE - SIDE_H * 0.5;
        const SIDE_BOTTOM: f32 = CENTRE_Y - SIDE_RISE + SIDE_H * 0.5;
        // Titillium Web's descender is 0.4 of its cap; 0.45 leaves a margin.
        const SECOND_LINE_LOW: f32 = SIDE_NAME_Y + SIDE_NAME_LEAD + SIDE_NAME_CAP * (0.5 + 0.45);
        const {
            // Text sits 52 px inside the platter's outline horizontally and 36 px vertically.
            assert!(MID - SIDE_DX - SIDE_NAME_W * 0.5 >= GLASS_X0 + INSET - 0.5);
            assert!(MID + SIDE_DX + SIDE_NAME_W * 0.5 <= GLASS_X1 - INSET + 0.5);
            assert!(COUNT_RIGHT <= GLASS_X1 - INSET);
            assert!(CARD_HEAD_Y - FOCUS_CAP * 0.5 >= 36.0);
            assert!(SECOND_LINE_LOW <= CARD_H - 36.0);
            assert!(CENTRE_Y + CENTRE_H * 0.5 <= CARD_H - 36.0);
            // The cards keep their gap; each divider lies in it.
            assert!(SIDE_DX - SIDE_W * 0.5 - CENTRE_W * 0.5 >= SIDE_GAP - 0.01);
            assert!(DIVIDER_DX > CENTRE_W * 0.5 && DIVIDER_DX < SIDE_DX - SIDE_W * 0.5);
            // Top to bottom: the header, a crossing's category name, the side card, its name (two
            // lines at most); the centre card and its name.
            assert!(CENTRE_Y + CENTRE_H * 0.5 + 16.0 <= CARD_NAME_Y - FOCUS_CAP * 0.5);
            assert!(CARD_NAME_Y + FOCUS_CAP * (0.5 + 0.45) <= CARD_H - 36.0);
            assert!(CARD_HEAD_Y + FOCUS_CAP * 0.5 < DIVIDER_TOP);
            assert!(DIVIDER_TOP < CROSSING_LABEL_Y - SIDE_NAME_CAP * 0.5);
            assert!(CROSSING_LABEL_Y + SIDE_NAME_CAP * 0.5 + 24.0 <= SIDE_TOP);
            assert!(SIDE_BOTTOM + 16.0 <= SIDE_NAME_Y - SIDE_NAME_CAP * 0.5);
            // A divider ends with the centre card.
            assert!(DIVIDER_BOTTOM <= CARD_H - 36.0);
            // The ten-foot floor holds for every name.
            assert!(SIDE_NAME_CAP >= 34.0);
        }
    }

    #[test]
    fn a_side_name_takes_two_balanced_lines_only_when_it_must() {
        // Ten units a character, so the arithmetic is plain.
        let w = |s: &str| s.chars().count() as f32 * 10.0;
        assert_eq!(split_name("Tesla ADAS", 324.0, w), ("Tesla ADAS", None));
        assert_eq!(
            split_name("Vision Spatial Glass", 150.0, w),
            ("Vision", Some("Spatial Glass"))
        );
        assert_eq!(
            split_name("AMG MBUX Superscreen", 150.0, w),
            ("AMG MBUX", Some("Superscreen"))
        );
        assert_eq!(
            split_name("Shibuya Chromatic Prisma", 200.0, w),
            ("Shibuya", Some("Chromatic Prisma"))
        );
        // No space: one line, never cut short.
        assert_eq!(
            split_name("Supercalifragilistic", 100.0, w),
            ("Supercalifragilistic", None)
        );
        // With the shipped face at the card's 34 px: the board's long names.
        let (fonts, text) = shipped_fonts();
        let style = TextStyle::new(text, SIDE_NAME_CAP);
        let measure = |s: &str| fonts.measure(s, &style).width;
        assert_eq!(split_name("Tesla ADAS", SIDE_NAME_W, measure), ("Tesla ADAS", None));
        assert_eq!(split_name("Retro Cyber", SIDE_NAME_W, measure), ("Retro Cyber", None));
        for (name, a, b) in [
            ("AMG MBUX Superscreen", "AMG MBUX", "Superscreen"),
            ("AMG MBUX Supersport", "AMG MBUX", "Supersport"),
            ("Vision Spatial Glass", "Vision", "Spatial Glass"),
        ] {
            assert_eq!(split_name(name, SIDE_NAME_W, measure), (a, Some(b)));
            assert!(measure(a) <= SIDE_NAME_W && measure(b) <= SIDE_NAME_W, "{name}");
        }
        // Every catalog name is shown whole, on one line or two, and a one-line name that is too
        // wide has no space to break at.
        for e in &fh6_clusters::catalog::CATALOG {
            match split_name(e.display, SIDE_NAME_W, measure) {
                (a, None) => {
                    assert_eq!(a, e.display);
                    assert!(measure(a) <= SIDE_NAME_W || !a.contains(' '), "{}", e.display);
                }
                (a, Some(b)) => assert_eq!(format!("{a} {b}"), e.display),
            }
        }
    }

    #[test]
    fn the_idle_dim_deepens_the_underlay_as_one_screen() {
        assert!(
            (underlay_dimmed(1.0, 1.0) - underlay(1.0)).abs() < 1e-6,
            "awake: unchanged"
        );
        let dimmed = underlay_dimmed(1.0, 0.35);
        let through = 1.0 - dimmed;
        // The menu's pixels fall to 35% of their encoded value, so the game's must too.
        let want = (1.0 - DIM) * 0.35;
        assert!(
            (through - want).abs() < 1e-5,
            "the game keeps the menu's share of light"
        );
        assert!(
            (underlay_dimmed(0.0, 1.0)).abs() < 1e-6,
            "closed and awake: no underlay"
        );
    }
}
