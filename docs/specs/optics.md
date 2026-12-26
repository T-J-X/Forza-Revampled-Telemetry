# Optics: the equations behind glass, light and spectra

**Status:** in force from 2026-11-27. It replaces card P8-1 of [phase-8-materials-and-shaders.md](phase-8-materials-and-shaders.md) and corrects the optics in card P8-2 and in `docs/design/RESEARCH.md` (see [§11](#11-what-this-corrects)).

**Rule:** every glass, reflective or spectral effect in a cluster, the OSD or the scrim uses the equations here. A cluster that needs an effect this document does not have adds it here first, with its source and a unit test, and only then uses it.

**Where the code is:**
- `crates/fh6-kit/src/optics.rs` is the CPU reference: one pure function per equation, each with a unit test against a known value ([§13](#13-tests)).
- `crates/fh6-kit/src/shaders/shape.wgsl` (`optic_glass`) evaluates the same equations per pixel, for glass and for metal (`OpticalGlass::metal`).
- `crates/fh6-kit/tests/glass_gpu.rs` compares rendered pixels with the CPU reference and runs the conservation checks on the GPU.

---

## 0. Conventions

- The screen is the xy plane, y down. z points at the viewer. Lengths are local units (4K pixels at user scale 1).
- The viewer is orthographic: every view ray runs along −z, so the view vector is $\mathbf v = (0, 0, 1)$ everywhere.
- Colour is linear light. A formula with a subscript $c$ is evaluated once per channel, R, G and B.
- $\eta$ is the index of the medium a ray enters divided by the index of the medium it leaves. Air is 1 (its real index, 1.0003, is ignored).

## 1. Materials

Each material has one dispersion formula. Its index at any wavelength, its Abbe number and its normal reflectance all follow from that formula; none is typed in separately.

Sellmeier form, $\lambda$ in µm:

$$n^2(\lambda) - 1 = \sum_{i=1}^{3} \frac{B_i \lambda^2}{\lambda^2 - C_i}$$

| Material (`Dispersion::…`) | $B_1, B_2, B_3$ | $C_1, C_2, C_3$ (µm²) | $n_d$ | $V_d$ | $R_0$ | Source |
|---|---|---|---|---|---|---|
| Synthetic sapphire, ordinary ray (`SAPPHIRE`) | 1.4313493, 0.65054713, 5.3414021 | 0.0726631², 0.1193242², 18.028251² | 1.7682 | 72.3 | 0.0770 | [S1] |
| Schott N-BK7 crown glass (`CROWN_BK7`) | 1.03961212, 0.231792344, 1.01046945 | 0.00600069867, 0.0200179144, 103.560653 | 1.5168 | 64.17 | 0.0422 | [S2] |
| Fused silica (`FUSED_SILICA`) | 0.6961663, 0.4079426, 0.8974794 | 0.0684043², 0.1162414², 9.896161² | 1.4585 | 67.8 | 0.0348 | [S3] |
| Cast PMMA, acrylic (`PMMA`) | 1.1819, 0, 0 | 0.011313, 0, 0 | 1.4906 | 53.2 | 0.0388 | [S41] |

- $n_d$ is the index at the helium d line, 587.56 nm.
- The Abbe number is $V_d = (n_d - 1)/(n_F - n_C)$, with F = 486.13 nm and C = 656.27 nm [S4].
- $R_0 = \left(\frac{n - 1}{n + 1}\right)^2$ is the reflectance at normal incidence ([§3](#3-fresnel-reflectance)).
- Sapphire is birefringent by 0.008 [S5]. The kit uses the ordinary ray only.
- **The Liquid Glass family is sapphire.** The other two are available to any cluster.

A material known only by $n_d$ and $V_d$ uses the two-term Cauchy form $n(\lambda) = A + B/\lambda^2$ [S6], fitted through both numbers (`Dispersion::from_abbe`):

$$B = \frac{n_d - 1}{V_d\,(\lambda_F^{-2} - \lambda_C^{-2})}, \qquad A = n_d - \frac{B}{\lambda_d^2}$$

Cauchy holds for normal dispersion in the visible range only [S6]. For N-BK7 it stays within 0.001 of the Sellmeier index from 440 to 660 nm (tested).

**Borosilicate 3.3** (the tubes and the ampoule of `KineticLiquidMetal`, a lab instrument's glass) is known by its two catalogue lines only, so it uses the Cauchy fit above through `Dispersion::from_abbe(1.4714, 66.0)`. SCHOTT gives BOROFLOAT 33 an index $n_d$ = 1.47140 and a principal dispersion $n_F - n_C$ = 71.4 × 10⁻⁴, so $V_d$ = 0.47140 / 0.00714 = 66.0, and a density of 2.23 g cm⁻³ [S29]. Its $R_0$ is 3.6%.

**Water** (the rippled surface that the liquid-light caustic of `tools/asset-forge` is traced through) is used at one index only, $n = 1.333$: the tabulated value at 550 and 575 nm for liquid water at 25 °C [S23]. The same table gives 1.339 at 400 nm and 1.331 at 700 nm; [§5](#5-dispersion) says why one index is enough there.

## 2. The surface comes from the outline

A glass piece is described by its outline, a signed distance field $d(x, y)$ that is negative inside. Its top surface is a height above the rim, a function of the distance inwards $s = -d$:

$$u = \mathrm{clamp}(s / w,\ 0,\ 1), \qquad h(s) = H\,\bigl(1 - (1 - u)^k\bigr)^{1/k}$$

| Symbol | `Profile` field | Meaning |
|---|---|---|
| $H$ | `thickness` | Rise of the top surface above the rim |
| $w$ | `bevel` | Width of the rounded edge, measured inwards from the outline |
| $b$ | `base` | Glass below the rim level, down to the plane the piece sits on |
| $k$ | `exponent` | Shape of the edge: 1 is a chamfer, 2 a circular arc, larger a squarer shoulder |

With $k = 2$ and $H = w = R$ on a circle of radius $R$, the piece is a hemisphere (tested). With $w$ smaller than the piece, it has a flat top with a rounded edge. The edge is a quadrant of a superellipse, the profile family of superquadrics [S24].

The unit surface normal follows from the slope of $h$ and the gradient of the outline:

$$\mathbf n \propto \Bigl(H (1 - u)^{k-1}\,\nabla d,\ \ w\,\bigl(1 - (1 - u)^k\bigr)^{1 - 1/k}\Bigr)$$

It is horizontal at the rim, vertical on the flat top, and turns continuously between. Nothing else in this document paints an edge: every edge effect comes from this normal.

**Liquid merging.** Pieces in one group share one outline, the smooth union of their distances (the exponential smooth minimum of distance fields [S25]):

$$\mathrm{smin}_k(a, b) = \min(a, b) - k \ln\bigl(1 + e^{-|a - b|/k}\bigr) = -k \ln\bigl(e^{-a/k} + e^{-b/k}\bigr)$$

It is associative and commutative, so the result does not depend on the order of the pieces. It is smooth to every order, so normals and highlights have no crease where two pieces join. It never differs from the plain union by more than $k \ln N$ for $N$ pieces. $k$ is a length: pieces closer than a few $k$ start to bridge.

Two outlines a gap $g$ apart first touch when $\mathrm{smin}_k$ reaches zero midway between them, at $k = g / (2 \ln 2) = 0.72\,g$. So raising $k$ makes two pieces reach for each other and fuse through a neck, with neither piece moving.

**Surface waves.** A liquid surface carries waves. A ripple is a ring packet added to the height, at distance $r$ from where it started:

$$\eta(r) = A\,e^{-x^2}\cos(2\pi x), \qquad x = \frac{r - R}{\lambda}, \qquad \frac{d\eta}{dr} = \frac{A\,e^{-x^2}}{\lambda}\,\bigl(-2x\cos 2\pi x - 2\pi \sin 2\pi x\bigr)$$

with amplitude $A$, wavelength $\lambda$ and ring radius $R$ (animated outwards). The packet is a Gaussian-windowed cosine, a Gabor function [S26]. It is a shape chosen to look like the ring of waves that a drop sends across a liquid surface (the Cauchy–Poisson problem [S27]), not a solution of the capillary-wave equation, so its height and wavelength are design values held to the slope limit below. The surface is $h + \eta$, so the normal becomes $\mathbf n \propto (-\nabla h - \nabla\eta,\ 1)$ and everything after it (reflection, refraction, the highlight) follows without a special case. The steepest slope is about $2\pi A/\lambda$. Through a depth $D = H + b$ of glass a slope $\theta$ moves what lies under it by $D\tan(\theta - \theta_t)$ with $\sin\theta_t = \sin\theta / n$, so a wave over a numeral is kept under 5° (tested on the CPU and against the shader).

**Standing waves.** A liquid shaken up and down at frequency $f$ breaks into Faraday waves: a standing pattern at $f/2$ whose surface is a sum of plane waves sharing one wavenumber [S33]. The kit adds that sum to the height (`StandingWaves`, beside the ripple), with up to six waves:

$$\zeta(\mathbf p) = \sum_{i=1}^{N \le 6} A_i \cos\bigl(k\,\mathbf e_i \cdot (\mathbf p - \mathbf c) + \varphi_i\bigr), \qquad \nabla\zeta = -\sum_i k A_i\,\mathbf e_i \sin\bigl(k\,\mathbf e_i \cdot (\mathbf p - \mathbf c) + \varphi_i\bigr)$$

with unit directions $\mathbf e_i$, amplitudes $A_i$, phases $\varphi_i$, one wavenumber $k = 2\pi/\lambda$ and a centre $\mathbf c$. The gradient is exact, one sine and cosine per wave per pixel, so no texture or flipbook is involved and $k$, $A_i$ and $\varphi_i$ may change every frame. Two waves 90° apart give squares, three 120° apart hexagons, and six 30° apart a twelve-fold quasi-pattern: the patterns Faraday waves select [S33]. Each is unchanged by a turn of 90°, 60° or 30° about $\mathbf c$ (tested). A post pinned at the centre holds the surface still around it, so the height is eased in from a still radius $R_s$ over a band $W$:

$$\eta = w(r)\,\zeta, \qquad w = s^2(3 - 2s), \quad s = \mathrm{clamp}\Bigl(\frac{r - R_s}{W}, 0, 1\Bigr), \qquad \nabla\eta = w\,\nabla\zeta + \zeta\,w'(r)\,\hat{\mathbf r}$$

$w$ is $C^1$, so neither the height nor the normal has a crease at the band's edges. The normal follows as for the ripple, $\mathbf n \propto (-\nabla h - \nabla\eta,\ 1)$. The waves also turn the normal inside a pixel, by the second derivatives $-k^2 \sum_i A_i \cos(\ldots)\,\mathbf e_i \mathbf e_i^{\mathsf T}$ (the ease is taken as constant across a pixel); the shader adds that change to the pixel footprint of [§7](#7-specular-light), so a short wavelength on a mirror widens its highlights instead of breaking them into flickering dots. The amplitude, like the ripple's, scales with materialise. Its steepest slope is at most $k \sum_i |A_i|$ outside the still band and $\sum_i |A_i|\,(k + 1.5/W)$ inside it ($w'$ peaks at $1.5/W$); over a numeral seen through glass, the same 5° limit as the ripple applies. The shader takes $|k| \le 64$ and $|A_i| \le 10^4$, so the second derivatives stay finite.

**Materialise.** A piece appears by scaling $H$ and $b$ from 0 to their values. Lensing and highlights grow in; opacity is never ramped.

## 3. Fresnel reflectance

How much of the light a surface reflects, for unpolarised light meeting a dielectric at angle $\theta_i$ to the normal [S7]:

$$\cos\theta_t = \sqrt{1 - \frac{\sin^2\theta_i}{\eta^2}}, \quad r_\parallel = \frac{\eta\cos\theta_i - \cos\theta_t}{\eta\cos\theta_i + \cos\theta_t}, \quad r_\perp = \frac{\cos\theta_i - \eta\cos\theta_t}{\cos\theta_i + \eta\cos\theta_t}, \quad F = \tfrac12\bigl(r_\parallel^2 + r_\perp^2\bigr)$$

- For the view ray, $\cos\theta_i = \mathbf n \cdot \mathbf v = n_z$, so $F$ is evaluated per pixel from the normal of [§2](#2-the-surface-comes-from-the-outline).
- When the square root's argument is negative the ray is totally reflected and $F = 1$.
- Sapphire reflects 7.7% face-on, the same at 45° to within a point, and everything at grazing incidence. That rise is what draws the rim of a piece.

**Schlick's approximation** [S8], $F \approx R_0 + (1 - R_0)(1 - \cos\theta_i)^5$, is allowed only where the exact form is too costly. For the three materials above it is within 0.04 of the exact value, worst near 85° (tested). The glass shader uses the exact form.

### Conductors: mercury, chromium, gold, aluminium and ferrofluid

A metal or absorbing colloid has a complex index $\tilde n = n + ik$, the square root of its permittivity $\varepsilon = \varepsilon_1 + i\varepsilon_2$. With $|\varepsilon| = \sqrt{\varepsilon_1^2 + \varepsilon_2^2}$ [S7]:

$$n = \sqrt{\tfrac12\bigl(|\varepsilon| + \varepsilon_1\bigr)}, \qquad k = \sqrt{\tfrac12\bigl(|\varepsilon| - \varepsilon_1\bigr)}$$

The Fresnel equations of the dielectric case hold with $\eta$ replaced by $\tilde n$ (complex arithmetic, unpolarised average of $|r_\parallel|^2$ and $|r_\perp|^2$); face-on they reduce to

$$R_0 = \frac{(n - 1)^2 + k^2}{(n + 1)^2 + k^2}$$

- Liquid mercury at 2.27 eV (546 nm, the green mercury line) has $\varepsilon = -18.46 + 13.50\,i$ [S30], so $n$ = 1.485, $k$ = 4.546 and $R_0$ = 0.779. The same paper's Drude fit gives 0.765 ± 0.008 there.
- A conductor's reflectance dips only a little near its principal angle (no Brewster zero; mercury stays above 0.7) and reaches 1 at grazing incidence. A liquid-metal dash weights the studio its mercury mirrors by this curve (78% head-on, 100% at the edge), so the metal is a mirror of a measured strength, never a flat grey.
- **Per channel.** Like a dielectric ([§5](#5-dispersion)), a metal is evaluated at the three channel wavelengths, 611, 549 and 464 nm, with $n$ and $k$ interpolated linearly in measured tables (`optics::Metal`):
  - **Liquid mercury** [S31]: $(n, k)$ = (1.86, 5.09), (1.55, 4.64), (1.13, 3.98), reflecting 0.781, 0.779, 0.779 face-on (a neutral white mirror).
  - **Chromium** [S32]: reflects 0.55 to 0.56 face-on.
  - **Gold** (`Au`, Johnson and Christy 1972 [S45], `0.3679–0.8211 µm`): $(n, k)$ = (0.2234, 3.2036), (0.4283, 2.4599), (1.3353, 1.8725) at 611, 549, 464 nm, giving $R_0$ = 0.9240, 0.7882, 0.4039 (photopic $Y = 0.7790$; strong 5d→sp absorption edge below 550 nm gives gold its warm chromatic reflectance). Under CIE D65 broadband integration, linear sRGB red reaches `1.0628 > 1.0`, so LUT encoders clamp channels to `[0.0, 1.0]`.
  - **Aluminium** (`Al`, Rakić 1995 [S46], `0.36466–0.79478 µm`): $(n, k)$ = (1.3195, 7.3068), (1.0109, 6.6157), (0.6825, 5.6230) at 611, 549, 464 nm, giving $R_0$ = 0.9102, 0.9154, 0.9208 (achromatic high reflectance, photopic $Y = 0.9142$).
  - **Ferrofluid** (`ChronoMultiverse`, liquid hydrocarbon-carrier $\mathrm{Fe_3O_4}$ colloid at volume fraction $\phi = 0.118$, Ferrotec EMG 901 class): computed across `0.38–0.78 µm` via the Maxwell–Garnett effective medium approximation of Yerin, Lykhmanova and Yerina 2018 [S47], $\varepsilon_{\text{eff}} = \varepsilon_m \frac{2\varepsilon_m + \varepsilon_p + 2\phi(\varepsilon_p - \varepsilon_m)}{2\varepsilon_m + \varepsilon_p - \phi(\varepsilon_p - \varepsilon_m)}$, from the oleic/hydrocarbon carrier of Jones, King and Ward 2015 [S48] and $\mathrm{Fe_3O_4}$ magnetite of Querry 1985 [S49]. At 611, 549, 464 nm, $(n, k)$ = (1.5587, 0.0117), (1.5610, 0.0088), (1.5699, 0.0039), giving $R_0$ = 0.0477, 0.0480, 0.0492 (photopic $Y = 0.0480$, opaque dark-oil specular rising to $1.0$ at grazing). An unlabelled `2.9 + 0.015i` quote (`R0 = 0.2373`) corresponds to a dense paste rather than an open liquid ferrofluid pool.
- **The shader's form.** The shader evaluates the same reflectance without complex numbers [S7]: with $t = n^2 - k^2 - \sin^2\theta$, $a^2 + b^2 = \sqrt{t^2 + 4n^2k^2}$ and $a = \sqrt{(a^2 + b^2 + t)/2}$,

$$R_s = \frac{a^2 + b^2 - 2a\cos\theta + \cos^2\theta}{a^2 + b^2 + 2a\cos\theta + \cos^2\theta}, \qquad R_p = R_s\,\frac{(a^2 + b^2)\cos^2\theta - 2a\cos\theta\sin^2\theta + \sin^4\theta}{(a^2 + b^2)\cos^2\theta + 2a\cos\theta\sin^2\theta + \sin^4\theta}, \qquad F = \tfrac12(R_s + R_p)$$

  It agrees with the complex form within 1e-4 at every angle for $n$ from 0.05 to 3.2 (tested).
- **What a metal pixel shows.** A metal transmits nothing; what it does not reflect it absorbs within nanometres. So [§8](#8-what-one-pixel-of-glass-shows) loses its transmitted term, $L_c = F_c\,E_c(\mathbf r) + S_c$, with the conductor's $F$ in the key light's lobe too, and the piece is opaque ($a = 1$): it shows black where it mirrors black, so off pixels stay off. Refraction, absorption and frost do not apply.
- Code and tests: `crates/fh6-kit/src/optics.rs` (`Conductor`, `Metal`, `index_from_permittivity`, `fresnel_conductor`, `fresnel_conductor_real`); `OpticalGlass::metal` draws it.

## 4. Refraction through a piece

Snell's law, $\sin\theta_i = \eta \sin\theta_t$, in vector form [S7]. With $\mathbf v$ pointing away from the surface:

$$\boldsymbol\omega_t = -\frac{\mathbf v}{\eta} + \Bigl(\frac{\cos\theta_i}{\eta} - \cos\theta_t\Bigr)\mathbf n$$

**The contact model.** A piece sits in optical contact with the plane that carries what it shows (its instrument light, the layers drawn before it, the captured game frame). The plane is $b$ below the rim. The refracted view ray starts on the top surface at height $h$ and meets the plane after travelling

$$\ell = \frac{h + b}{-\omega_{t,z}}, \qquad \boldsymbol\Delta = \ell\,(\omega_{t,x},\ \omega_{t,y})$$

The pixel shows the plane at $\mathbf p + \boldsymbol\Delta$. $\ell$ is the path length that absorption uses ([§6](#6-absorption)).

What follows from this, with no further tuning:
- Under the flat top the ray is not bent: $\boldsymbol\Delta = 0$. Numerals placed there stay undistorted (tested).
- On the bevel the ray bends inwards, so the edge shows content from further inside the piece. At the rim the displacement is $b\sqrt{\eta^2 - 1}$: 1.46 $b$ for sapphire (tested).
- A hemisphere magnifies what is under its centre by its index, 1.77× for sapphire (tested). This is the known behaviour of a hemispherical contact magnifier.
- Radiance is not scaled by the magnification. Along a refracted path $L / n^2$ is conserved [S9], and the content plane is inside the glass on both ends of the comparison, so a magnified numeral is larger, not brighter.

**Contact magnifier.** A lens resting on what it shows (a reading stone, a dome magnifier, a watch's date lens [S34]) is this contact model with a round outline. Its top is a sphere of radius $R$ at the vertex and the plane lies a depth $t$ below the vertex. One refracting surface with the object in the glass [S28], $n/t + 1/s' = (n - 1)/R$, gives the virtual image at $s' = tR / ((n - 1)t - nR)$ and the lateral magnification

$$m = -\frac{n\,s'}{t} = \frac{n}{n - (n - 1)\,t/R}, \qquad t = R\,\frac{n\,(1 - 1/m)}{n - 1}$$

- A hemisphere on the page ($t = R$) magnifies by $n$: 1.7682 for sapphire (the test above).
- The aplanatic depth, $t = R(1 + 1/n)$, puts the object $R/n$ beyond the centre of the sphere, where it is imaged free of spherical aberration at $nR$ [S35], and magnifies by $n^2$: 3.1265 for sapphire.
- Sapphire gives ×2.5 at $t/R$ = 1.3811. The image stays virtual while $t/R < n/(n - 1)$, 2.3018 for sapphire.
- The kit builds such a lens as `Profile::magnifier(radius, m, n)`. From ×1 to ×$n$ it is an oblate dome with no base: for $k = 2$ the cross-section is an ellipse whose vertex radius is $w^2/H$, so $H = w\sqrt{n(1 - 1/m)/(n - 1)}$. From ×$n$ on it is a hemisphere ($H = w = R$) on a base $b = t - R$. The Liquid Glass pilot's gear dome ($w$ 160, $H$ 72, $b$ 24) gives 1.133 by this law, its measured "about 1.15".
- **Only a round outline magnifies both ways.** The surface comes from the distance to the outline (§2), so along the straight middle of a capsule, rounded rectangle or ellipse it is a cylinder: it magnifies across the long axis and not along it.
- **Away from the centre** the law is paraxial and the trace (`contact_image_radius`, Snell at the top and straight to the plane, as the shader does) takes over. At ×2.5 the radial magnification $dr/dx$ stays within 2.5% of the centre value out to $0.8R$, the most even field of any sapphire contact dome (×2.4: 6.9%). From ×2.75 on the view folds: the content radius $x(r)$ stops growing at some $r_f$, and from there to the rim the lens shows a thin mirrored band of what it already showed. ×2.8 folds at $0.98R$, inside the rim's own reflection; ×$n^2$ folds at $0.903R$ (`contact_fold_radius`). The rim still shows the plane $b\sqrt{n^2 - 1}$ in from the edge.

**A moving lens.** Under a lens of magnification $m$ centred at $c$, a scale point $x$ is seen at $c + m(x - c)$. With $x$ fixed and the lens moving at $v$, the image moves at $(1 - m)\,v$: backwards through a magnifier, 1.5 times the lens's speed at ×2.5. Over an exposure $\Delta t$ (a frame, or the eye's integration time) a point draws a streak $|1 - m(r)|\,v\,\Delta t$ long along the direction of travel, shorter towards the rim where $m$ is lower. The kit draws one frame at a time and blurs nothing by itself; a dash that wants the streak draws it from this length (`moving_lens_image_velocity`, `moving_lens_smear`).

**Light guides.** An edge-lit slab (LumenEtch's engraved acrylic, an edge-lit sign) carries light by total internal reflection. Light entering an edge from air refracts into a cone within the critical angle $\theta_c = \arcsin(1/n)$ of the edge normal, so it meets the faces at $90° - \theta_c$ or more, which totally reflects whenever $n > \sqrt 2$ (`edge_light_is_trapped`): for PMMA ($\theta_c$ = 42.14°) every ray that enters is trapped until it meets the etch or the opposite edge. With $h$ the distance from the lit edge, $\Phi$ the guided flux per unit width and $\kappa(h)$ the share the etch scatters out per unit length [S42]:

$$\frac{d\Phi}{dh} = -\kappa\,\Phi, \qquad B = \kappa\,\Phi.$$

A **uniform etch** ($\kappa = 1/\lambda$) gives $\Phi = \Phi_0 e^{-h/\lambda}$ and fades away from the edge: over a 500 px slab with $\lambda$ = 600 px, 43.5% reaches the top and the glow falls to 70% at 214 px (`uniform_etch`). A **graded etch** $\kappa = 1/(L + \varepsilon - h)$ gives $\Phi = \Phi_0 (L + \varepsilon - h)/(L + \varepsilon)$ and the same brightness $B = \Phi_0/(L + \varepsilon)$ at every height, which is what sign makers do by engraving deeper further from the LEDs; the cap $\varepsilon$ is needed because the uncapped etch's last pixel would have to take everything, and it leaves $\varepsilon/(L + \varepsilon)$ for the top edge, 4.76% for $\varepsilon$ = 25 px on 500 (`graded_etch`, `graded_etch_top_escape`). `etch_step` advances the law exactly over one step and conserves the light, so a dash can march any $\kappa(h)$ down a column. Guided rays keep their angle to the lit edge, so they meet the opposite edge as they entered and pass $T(\theta)^2$: of a Lambertian source's guided light, 92.1% leaves the far edge of PMMA (96.1% head-on), which makes the far edge, not the sides, the bright line (`opposite_edge_exit`). Neighbouring LEDs $p$ apart mix from $p/(2\tan\theta_c)$ = 0.553 $p$ into PMMA; nearer the edge each shows as its own hot spot (`led_mixing_distance`).

**Fibres.** A step-index fibre of core $n_1$ and cladding $n_2$ accepts and throws light within $n_0\sin\theta_{max} = \mathrm{NA} = \sqrt{n_1^2 - n_2^2}$; inside, the steepest guided ray runs at $\arccos(n_2/n_1)$ to the axis and meets the wall at the critical angle [S43]. For the catalog's glass pair 1.48 / 1.46, NA = 0.2425 and the half-angle is 14.03°; for PMMA fibre, 1.49 / 1.40, NA = 0.510 and 30.66° (`numerical_aperture`, `acceptance_half_angle`, `guided_internal_angle`). A smooth side shows nothing: light leaves only at the tip, in that cone, so a lit end-glow fibre seen from the side is dark, and showing light along it is side glow, a deliberately rough core that scatters out $\alpha\Phi$ with $\Phi = \Phi_0 e^{-\alpha s}$ (`side_glow_attenuation`: $\alpha = \ln(1/\text{share})/L$ keeps that share for the tip). **Bends leak** [S44]: round a bend of radius $R$ (to the axis, core radius $a$) a ray keeps $b = r\cos\psi$ and escapes where it meets the outer wall at $b/(R + a) < n_2/n_1$, so a ray running along the axis by the inner wall stays trapped only for

$$\frac{R}{a} \ge \frac{n_1 + n_2}{n_1 - n_2},$$

147 for the glass pair and 32.1 for PMMA (`bend_leak_free_ratio`); steeper rays leak at any radius. `bend_loss` integrates the share lost at the first bend in the plane of the bend (rays uniform across the core and in angle; no skew rays, so it is a model for the look): 33% at $R/a$ = 147 for the glass pair, 5.6% for PMMA. The steepest path is $n_1/n_2$ times the axial one, so a pulse spreads by $n_1/n_2 - 1$ of the distance, 1.37% and 6.43% (`modal_spread`). Light crosses a 500 px fibre in under a nanosecond; any visible pulse is stylised motion.

## 5. Dispersion

Refraction is evaluated once per channel, each with its own index:

$$\eta_c = n(\lambda_c), \qquad \lambda_R = 611\ \text{nm}, \quad \lambda_G = 549\ \text{nm}, \quad \lambda_B = 464\ \text{nm}$$

These are the dominant wavelengths of the sRGB primaries (derived in a test from [S10] and [S11]). The light being bent comes from a display, where each channel is a narrow band around its primary, so one index per channel is the dispersion of an RGB image; no fringe colours are painted.

- For sapphire $\eta_R, \eta_G, \eta_B$ = 1.7669, 1.7705, 1.7778, a spread of 0.011.
- **Real dispersion is small.** Through a 40 px deep sapphire edge the blue and red images separate by well under a pixel. It becomes visible only through thick pieces and prisms. The earlier fixed 1.5 px red and blue split was not physical.
- Fresnel uses the same per-channel index, so reflections are about 2% stronger in blue than in red.

**The liquid-light caustic is traced at one wavelength.** Its tile is a single channel that the dash tints with the palette, so a spectral trace would have no colour to keep. Water's index falls by 0.008 from 400 to 700 nm [S23], which moves each caustic line by $\Delta n / (n - 1) = 2.4\%$ of its offset from the undeflected ray: at most about 1.5 px for a 64 px cell on screen, a softening and never a fringe. The floor under the water sits at the ripples' mean focal depth, $f = n / \bigl((n - 1)\,\kappa\bigr)$ for a surface of curvature $\kappa$: the paraxial focus of one refracting surface [S28].

**Broadband light** (the coating colour in [§9](#9-thin-film-coating)) is integrated over wavelength and converted to linear sRGB:

$$(X, Y, Z) = \int L(\lambda)\,(\bar x, \bar y, \bar z)(\lambda)\,d\lambda, \qquad \begin{pmatrix} R \\ G \\ B \end{pmatrix} = \begin{pmatrix} 3.2406 & -1.5372 & -0.4986 \\ -0.9689 & 1.8758 & 0.0415 \\ 0.0557 & -0.2040 & 1.0570 \end{pmatrix} \begin{pmatrix} X \\ Y \\ Z \end{pmatrix}$$

The colour matching functions are the multi-lobe fit of [S10]; the matrix is IEC 61966-2-1 [S11]. `spectrum_to_linear_srgb` balances the result so a flat spectrum is display white.

## 6. Absorption

Glass darkens and colours light in proportion to the distance travelled in it, the Beer-Lambert law [S12]:

$$T_c(\ell) = e^{-\sigma_c\,\ell}$$

A tint is given as the internal transmittance $T_{\mathrm{ref},c}$ at a reference depth $d_{\mathrm{ref}}$, which sets $\sigma_c = -\ln T_{\mathrm{ref},c} / d_{\mathrm{ref}}$. So a piece twice as thick transmits the square (tested), an oblique ray through the bevel is tinted more than a ray through the flat top, and a thin piece is nearly clear. Tint is never a flat alpha.

## 7. Specular light

**Environment.** The surface mirrors its surroundings along

$$\mathbf r = -\mathbf v + 2\,(\mathbf n \cdot \mathbf v)\,\mathbf n$$

and reflects the environment radiance $E_c(\mathbf r)$ weighted by $F_c$. The environment is a studio map when present and an analytic studio otherwise. It turns about the view axis with the virtual light, so every reflection moves together.

**The studio.** A surface whose normal is tilted by $\theta$ from the view axis mirrors the direction at elevation $90° - 2\theta$ above the plane of the screen. Clear glass on a dark ground shows its shape only where its edges mirror a light, which studio photographers call dark-field lighting: light lines against a dark background [S21]. The analytic studio is built for that. The rendered studio map (the Liquid Glass recipe in `tools/asset-forge`) has the same lights, plus a cyclorama that carries the ComfyUI studio panorama at radiance 0.3 (`assets/clusters/liquid_glass/ASSETS.md`):

| Light | Where (azimuth clockwise from 3 o'clock, elevation above the screen) | Radiance | What it draws on a rounded edge |
|---|---|---|---|
| Horizon ring | all the way round, elevation 0° to 9° | 0.9, plus 5.0 $\cos^6$ towards azimuth −135° and (1.98, 2.2, 2.46) $\cos^6$ towards 45° | one thin line along the whole outline, where $\theta$ is between 40.5° and 45° |
| Key strip | azimuth −135°, elevation 40°, 74° × 9° | 8 | a second, shorter line further in ($\theta \approx 25°$), up and to the left |
| Far strip | azimuth 45°, elevation 25°, 105° × 7° | (4.2, 4.7, 5.2) | a thin cool line down and to the right ($\theta \approx 32°$) |
| Sky | above, soft | up to 0.1 | a faint lift on edges that face up |

A face tilted $\theta$ mirrors the direction $2\theta$ off the view axis. The rendered map is black within 44° of the axis (fading in by 45°, short of the key's nearest edge at 45.4°), so every face tilted less than 22° mirrors black and the numerals under it keep their contrast; the analytic studio has only its faint sky there (radiance at most 0.1). Every light is a long strip: a short card shows as a card wherever a ripple holds a rim's tilt still for a few frames.

**Ring light.** A Faraday-wave photograph is lit by a ring of lamps round the dish, with the camera on the axis: Edwards and Fauve used 30 lamps on a 14.5 cm radius with the camera 128 to 165 cm above, so the ring sat 5.0° to 6.5° off the axis; in Kudrolli and Gollub's rig the bright facets were those sloped 4.2°, which mirror a ring 8.4° off it [S33][S36]. The studio is dark there, so a gentle wave field would mirror black under it. `OpticalGlass::ring` (`RingLight`) adds that ring: a band of angular width $w$ on the cone $\alpha$ off the view axis, lit over the screen azimuths $\phi_0$ to $\phi_1$ (clockwise from 3 o'clock) with radiance $L_c$. Since a face tilted $\theta$ towards azimuth $\psi$ mirrors $\mathbf r$ at $2\theta$ off the axis and at the same azimuth $\psi$, the ring lights exactly the facets tilted

$$\theta = \alpha/2 \pm w/4 \quad\text{towards}\quad \phi_0 \le \psi \le \phi_1,$$

and the pixel shows $F_c\,L_c$ there. Both the band and the arc are box-filtered over the pixel's footprint $s$ (half the patch width on the environment, at least $5\times10^{-4}$ rad): with $x = \arccos r_z - \alpha$,

$$\text{band} = \frac{\operatorname{clamp}(x + w/2,\,-s,\,s) - \operatorname{clamp}(x - w/2,\,-s,\,s)}{2s},$$

and the arc the same in azimuth with half width $s/\sin\alpha$. The filter keeps the ring's light: across the ring the band integrates to $w$ at any footprint, and its peak is $\min(1, w/2s)$, so a ring thinner than the footprint dims rather than breaking into dots (tested). An arc of a whole turn or more is the full ring, one of 0 or less is dark. The ring is fixed to the screen (it does not turn with the environment), adds to the studio or the map, not the uniform field, and is scaled by the environment gain. It costs one record (shared with the standing waves) and per pixel an arccosine, plus an arctangent when the arc is not the full ring. Two options bring it nearer a real lamp ring; both are a **design model** (a box filter and a constant term chosen to look like a diffused lamp ring), with no measured source. A **soft edge** $\sigma$ (`RingLight::soft`): a lamp behind a diffuser ends on a roll-off, not a knife edge, so the band and the arc are box-filtered over $\max(s, \sigma)$ instead of $s$. While $\sigma$ is under $w/2$ the band keeps its peak and each edge ramps over $2\sigma$, half lit on the edge line, and the band still integrates to $w$ (tested). A mirrored contour then has a bright core and faint flanks, which widen where the slope changes slowly, instead of a constant-width line. A **base glow** $L_b$ (`RingLight::base`): an unlit diffuser still carries some light, so the whole band, lit arc or not, adds $L_b$ with the band's profile. A facet that mirrors an unlit stretch of the ring then shows it dimly, and a contour that runs off the lit arc closes faintly instead of ending in a hook. Both default to 0, the hard dark ring above. The base rides in the record's spare `g1.yzw`, the soft edge in `colors[7].w`, so the cost is unchanged.

**The plane under the piece.** A mirrored ray with $r_z < 0$ meets the screen itself, a distance

$$D = (h + b)\,\frac{\lVert\mathbf r_{xy}\rVert}{-r_z}$$

away, and the surface mirrors what is drawn there. The studio behind the plane of the screen is never seen. $D$ is 0 at the rim and grows without bound as the tilt falls to 45° ($r_z \to 0$), so the band of the bevel between the rim and the 45° line mirrors the whole plane round the piece, squeezed into a few pixels: tens of pixels of the plane per pixel of the band on a rounded edge. That band is filtered over the pixel's footprint like the environment (pixel footprint, below), never point-sampled. A point sample there shows a thin mark tens of pixels away as a speck that jumps on and off when the mark or the piece moves by a pixel: the glyph fragments and dotted arcs that the VernierLoupe review panel found in its lenses and in the pilot's gear lens (2026-11-30), which looked like light leaking past the outline.

- **Across the slope** one pixel moves the hit point by $D(s + \tfrac12) - D(s - \tfrac12) - 1$ device pixels along the outward direction, with $D$ from the profile of [§2](#2-the-surface-comes-from-the-outline) at the two edges of the pixel. It is a finite difference because $dD/ds$ is unbounded at the rim; at the rim it is $D$ half a pixel in.
- **Along the outline** one pixel moves it by the step itself plus $(h + b)\,\partial\mathbf q$, the turn of $\mathbf q = \mathbf r_{xy} / (-r_z)$ with the normal there, $\partial\mathbf q = \partial\mathbf r_{xy} / (-r_z) + \mathbf q\,\partial r_z / (-r_z)$.
- **The filter** averages the plane over that parallelogram with one anisotropic read of the backdrop's mip chain (`BACKDROP_MIPS`, 5 levels, full to 1/16 resolution, in `renderer.rs`), the parallelogram's edges as the two gradients: the sampler takes up to 16 trilinear samples along the longer edge at the level the shorter edge needs, as for the environment map. Each edge is capped at 256 pixels and the shorter one at 16, so the read never needs a coarser level and leaves no gaps between its samples; only the sliver of a bevel just past 45° has a longer footprint, and there the 256 pixels round the hit stand for the rest of the strip. A hand-written loop of 16 taps did the same at 0.03 to 0.05 ms more per cluster, and its registers slowed every shape the shader draws by as much again. Beyond the drawn area nothing lies on the plane, so a hit there is black.
- **Where the mips are built.** By four small downsample passes after the backdrop's snapshot, only over the layer's optical glass and 256 device pixels round it (`MIRROR_REACH`), with 136 pixels more (scaled to every level) for the read's footprint (`MIRROR_MARGIN`: how the sampler spreads its 16 samples is the driver's, and lavapipe keeps the finer level and spaces them out, so a sample lands up to 128 pixels from the centre; with a 10 or 18 texel margin the goldens read texels an earlier cluster left there and were not byte-identical from run to run): building them over a whole 4K work rectangle cost the OSD 0.15 to 0.2 ms per glass layer, and seven levels (six passes) cost 0.033 ms a layer on a cluster. The same chain as compute dispatches cost more (0.06 to 0.08 ms a layer). A hit further out reads the region's nearest edge instead. Only the sliver of a bevel just past 45° mirrors the plane that far out, and a pixel there averages hundreds of pixels of it, so the edge stands in for a mean that is close to black on an OLED dash.
- **What it keeps.** Over a uniform plane the average is the plane, so a piece with no light of its own stays invisible there, $F$ reflected plus $1 - F$ transmitted (tested on the GPU). A thin bright mark far out shows as the average of the strip that holds it, a faint reflection that holds still when the mark moves by two pixels (tested on the GPU).

The shader used to cap $1/(-r_z)$ at 4. That put a fixed ring $4(h + b)$ out onto the band just inside 45° and showed it there barely minified, which is where the legible fragments came from. The cap is gone: near 45° the hit runs off the drawn area and the band mirrors black, as it would.

**Pixel footprint.** A rounded edge turns through many degrees inside a few pixels, so a pixel mirrors a patch of the environment, not a point. Along the slope the normal's tilt is $\theta = \arctan(G/U)$ with $G = \lVert\nabla h^k\rVert$ and $U = k\,h^{k-1}$ (§2), which turns at

$$\frac{d\theta}{ds} = \frac{G'\,U - G\,U'}{G^2 + U^2}, \qquad G' = -\frac{H^k\,k\,(k-1)\,(1-u)^{k-2}}{w^2}, \qquad U' = \frac{(k-1)\,G}{h}$$

(for a hemisphere of radius $R$ this is $-1/(R\cos\theta)$; tested). Across the slope it turns by $\kappa \sin\theta$, where $\kappa = \nabla^2 d$ is the curvature of the outline's level line. Those two changes of $\mathbf n$ per pixel give the change of $\mathbf r$, and the environment is filtered over that patch: the map is sampled anisotropically with those two gradients, and the edges of the analytic lights are softened by half the patch width. The key light's lobe is filtered the same way, by widening its roughness with the spread of normals inside the pixel [S22]:

$$\alpha'^2 = \alpha^2 + \min\!\Bigl(2\sigma^2\bigl(\lVert\partial_x \mathbf n\rVert^2 + \lVert\partial_y \mathbf n\rVert^2\bigr),\ \kappa_c\Bigr), \qquad \sigma^2 = \frac{1}{2\pi}, \quad \kappa_c = 0.18$$

$\sigma^2$ is the variance of a Gaussian pixel filter of peak 1, and the clamp bounds the error of the derivative estimate (tested). Without this a thin highlight on a tight edge breaks into flickering dots.

**Key light.** The one virtual light of a cluster is a directional light of irradiance $E_L$ along $\mathbf l$. Its highlight is a GGX microfacet lobe [S9][S13], with half vector $\mathbf h = (\mathbf l + \mathbf v)/\lVert \mathbf l + \mathbf v \rVert$ and roughness $\alpha$:

$$D(\mathbf h) = \frac{\alpha^2}{\pi\bigl(\cos^2\theta_h\,(\alpha^2 - 1) + 1\bigr)^2}, \qquad \Lambda(\theta) = \frac{\sqrt{1 + \alpha^2\tan^2\theta} - 1}{2}, \qquad G = \frac{1}{1 + \Lambda(\theta_l) + \Lambda(\theta_v)}$$

$$S_c = \frac{D(\mathbf h)\,G\,F_c(\mathbf v \cdot \mathbf h)}{4\,(\mathbf n \cdot \mathbf l)(\mathbf n \cdot \mathbf v)}\;E_{L,c}\,(\mathbf n \cdot \mathbf l)$$

$D$ integrates to 1 over projected solid angle, and with $F = 1$ the lobe never reflects more than arrives (both tested). The light's direction comes from the tokens (`light.azimuthDeg`, `light.elevationDeg`). The code (`common::VirtualLight`) sets the azimuth to $-135° + 25° \cdot \mathrm{clamp}(g_{lat} / 1.5,\ -1,\ 1)$, clockwise on the screen from 3 o'clock, so the light starts at the upper left and swings by up to 25° at 1.5 g of lateral acceleration. The whole rig also leans by `glass.optics.tiltDegPerG` (6°) per g of acceleration about the two screen axes (`OpticalGlass::aim`), so every piece's highlights travel together. A cluster may keep the environment level and lean only the key light (the Liquid Glass pilot does): the environment's dark cone then stays on the view axis at any G.

**Brushed metal.** Brushing or turning cuts parallel grooves, which spread the microfacet normals across the grooves and hardly along them, so the lobe has two roughnesses. In the surface's frame (x along the grooves, y across them, z the normal) the anisotropic GGX distribution and its Smith term are [S40]

$$D(\mathbf h) = \frac{1}{\pi\,\alpha_x\alpha_y\,\bigl(h_x^2/\alpha_x^2 + h_y^2/\alpha_y^2 + h_z^2\bigr)^2}, \qquad \Lambda(\boldsymbol\omega) = \frac{\sqrt{1 + (\alpha_x^2\omega_x^2 + \alpha_y^2\omega_y^2)/\omega_z^2} - 1}{2},$$

with $G = 1/(1 + \Lambda(\mathbf l) + \Lambda(\mathbf v))$ and the same $S_c$ as the key light above. With $\alpha_x = \alpha_y$ it is the isotropic lobe (tested), it integrates to 1 over projected solid angle, and with $F = 1$ it never reflects more than arrives (both tested). Since $\alpha_y > \alpha_x$, the highlight stretches **across** the grooves: a strut brushed along its length shows a soft sheen band along it, and a lathe-turned face (concentric grooves) shows a crisp line through its centre towards the light. `OpticalGlass::brushed` (`Brushed { across, along, grooves }`) sets it; the grooves run along the outline (square to the distance field's gradient, so a stroke is brushed along its length and a disc turns concentric), at a fixed angle, round a centre or out from it, and the screen direction is projected onto the surface, $\mathbf t = \mathrm{normalize}(\mathbf g - \mathbf n(\mathbf n\cdot\mathbf g))$, $\mathbf b = \mathbf n \times \mathbf t$. The pixel footprint widens both roughnesses by the same term as the isotropic lobe. `Brushed::from_principled(r, a)` maps a principled roughness and anisotropy as the asset kit sets them: $\alpha = r^2$, aspect $\sqrt{1 - 0.9a}$, $\alpha_y = \alpha/\text{aspect}$, $\alpha_x = \alpha\cdot\text{aspect}$ (Burley's mapping as the BionicSpaceframe research read it; unconfirmed). The strut swatch's 0.3 and 0.85 give $\alpha_y$ 0.1857 and $\alpha_x$ 0.0436, and $D$ falls to half its peak 6.98° from the normal across the grooves and 1.61° along them (tested). Grooves along the outline cost four extra outline samples per pixel on the level top; on lavapipe the 760 px disc costs 1% more than unbrushed.

## 8. What one pixel of glass shows

$$L_c = \underbrace{F_c\,E_c(\mathbf r) + S_c}_{\text{reflected}} \;+\; \underbrace{(1 - F_c)\,T_c(\ell_c)\,B_c(\mathbf p + \boldsymbol\Delta_c)}_{\text{transmitted}}$$

$B$ is what lies under the piece: the kit's layers drawn before the glass, over the captured game frame when `GlassRefraction` is on.

**Energy conservation.** A fraction $F$ is reflected and $1 - F$ transmitted, and they sum to 1 at every angle (tested against the Fresnel transmission coefficients, which are computed separately). Absorption only removes light. So with a uniform environment and a uniform backdrop of the same radiance and no absorption, a piece of glass is invisible. The GPU test renders exactly that and requires every pixel to equal the backdrop.

**Display light.** The overlay is composited over the game in sRGB-encoded values, not in linear light: the kit's resolve writes colour up to the alpha as coverage, $E(c/a)\,a$, and light beyond it as emission ($E$ is the sRGB encoding). So the equation above is evaluated on displayed linear light. What lies under the piece is first converted to the light it will show, the physics is done in linear light, and the result is converted back to the scene value that shows it at the piece's alpha. Without that step a 7.7% reflection would be written as 7.7% of the encoded range and show as 0.7% (the GPU Fresnel test caught exactly this).

**Alpha.** Where there is no captured frame to bend, the game shows through unbent and the piece hides the fraction it reflects or absorbs. Because the compositor multiplies encoded values, the game behind is attenuated by the encoded value of the glass's linear transmission:

$$a = 1 - E\bigl((1 - \bar F)\,\bar T\bigr)\,(1 - a_B)$$

with $a_B$ the alpha of the kit's own layers under the piece and the bars the mean over the three channels. Glass never fills its footprint with an opaque colour, so off pixels stay off.

**Pieces that overlap in one layer.** A glass layer bends the scene as it was when the layer began, and each piece writes its change of that scene, $L_i - B$, added to the target (`optic_glass` returns the value less the backdrop; the blend is additive). Under $k$ overlapping pieces a pixel shows $B + \sum_i (L_i - B)$. So every piece's rim shows wherever it lies, but the stack's transmission is first order in each piece's loss: $k$ flat pieces of transmittance $T_1$ pass $1 - k(1 - T_1)$, not $T_1^k$. The error is $\binom{k}{2}(1 - T_1)^2$ to second order: 0.7 points for two sapphire pieces, 4.3 points for four.

**Stacked floating pieces** (`VisionPetals`). Pieces that float over a light with an air gap under each have two faces each, and with no interreflection $k$ of them pass $T_2^k$, with $T_2 = (1 - R_0)^2 e^{-\sigma\ell}$ [S58]. Interreflections between the plates raise this; Stokes's pile-of-plates result in ray optics is $\tau_k = \tau_1 / (\tau_1 + k(1 - \tau_1))$ with $\tau_1 = (1 - R_0)/(1 + R_0)$ for a lossless plate [S58], 0.750 for two lossless sapphire plates against $(1 - R_0)^4$ = 0.726. A cluster draws such a stack in two parts:
- the underside, the face towards the light, as a multiply by $1 - R_0$ per piece under the glass layer (`BlendMode::Multiply`): multiplies compound exactly, so this part passes $(1 - R_0)^k$;
- the top face, the bend, the absorption and the rim, as the piece itself in the glass layer (the contact model, one face, $T_1 = (1 - R_0) e^{-\sigma\ell}$).

The light under $k$ pieces is then $B\,(1 - R_0)^k\,(1 - k(1 - T_1))$. One piece is exact ($T_2$). For sapphire with $\sigma\ell$ = 0.0082 (clarity 0.96 over 80 px, $\ell$ = 16 px) it gives 0.845, 0.708, 0.587 and 0.480 for $k$ = 1 to 4, against $T_2^k$ = 0.845, 0.714, 0.603 and 0.510 (tested in `vision_petals`). The overlay multiplies encoded values, but a multiply inside the frame works on linear light, so the factor is linear $1 - R_0$.

Thin bright lines must stay out of that shared backdrop wherever pieces overlap. Every piece writes $L_i - B$ with the same $B$, so a line under $k$ pieces is taken away $k$ times where it lies and given back $k$ times where the pieces show it, a few pixels off. Light that changes slowly survives this; a line turns black beside its bright copies. `VisionPetals` therefore draws its ring scale as light inside the glass layer (additive, so no piece takes it for its backdrop) and bends it itself: every point of a ring shows where the piece on top displays it (`fh6_kit::optics::view_through`), dimmed by the faces and the depth of all the pieces over it (`vision_petals/lines.rs`, tested to 0.6 px against the sight line).

## 9. Thin-film coating

For a cluster that wants a coated crystal. The Liquid Glass family is uncoated, because a coating removes the reflections that make it read as glass.

A film of index $n_1$ and thickness $t$ on a substrate $n_2$, seen from a medium $n_0$. The two interface reflections interfere with phase $\beta$ [S14][S15]:

$$\beta = \frac{2\pi\,n_1\,t\,\cos\theta_1}{\lambda}, \qquad R = \frac{r_{01}^2 + r_{12}^2 + 2\,r_{01} r_{12} \cos 2\beta}{1 + r_{01}^2 r_{12}^2 + 2\,r_{01} r_{12} \cos 2\beta}$$

$r_{01}$ and $r_{12}$ are the Fresnel amplitude coefficients of the two interfaces, evaluated for each polarisation and averaged.

Known values (all tested):
- No film gives the bare interface, 4.3% for crown glass.
- A quarter-wave film, $t = \lambda_0 / (4 n_1)$, of the ideal index $n_1 = \sqrt{n_0 n_2}$ reflects nothing at $\lambda_0$ [S14].
- Magnesium fluoride ($n_1$ = 1.38) on crown glass reflects 1.26% at its design wavelength, the "about 1%" of [S14].
- A slab in air matches the transfer-matrix closed form [S15].

**The colour of a coated sapphire.** One quarter-wave layer of magnesium fluoride tuned to 550 nm suppresses green most and leaves 0.1% in green, 0.4% in red and 1.2% in blue. Under white light that is a faint violet, hue `#9E51FF`, about a tenth as bright as the uncoated reflection. This replaces the guessed rim tint `#7B6CFF`.

### A film on a metal

For an oil slick on liquid metal (KineticLiquidMetal). The Airy sum above holds unchanged when the substrate absorbs, provided the substrate's index is the complex $\tilde n_2 = n_2 + i k_2$ of [§3](#conductors-mercury) and the amplitude coefficients are kept complex [S56]:

$$r = \frac{r_{01} + r_{12}\,e^{2i\beta}}{1 + r_{01} r_{12}\,e^{2i\beta}}, \qquad r_{12} = \frac{n_1 - \tilde n_2}{n_1 + \tilde n_2}\ \text{(normal incidence)}, \qquad R = |r|^2$$

Off normal, $r_{01}$ and $r_{12}$ are the s and p Fresnel coefficients with $\tilde n_2\cos\tilde\theta_2$ complex, averaged for unpolarised light. Because $r_{12}$ is complex, the metal adds a phase to the second reflection, so the minima do not fall at the dielectric quarter-wave thicknesses: for oil ($n_1$ = 1.47) on liquid mercury the photopic minima sit at 76, 264, 455 and 645 nm head-on (KineticLiquidMetal's `RESEARCH.md`, figure 02).

Known values (tested in the cluster's `physics.rs`):
- No film gives the bare metal: mercury at the channel wavelengths reflects 0.781, 0.779 and 0.779 face-on, as §3 states.
- A metal this reflective is only tinted by a film of oil: from 0 to 1200 nm the reflectance of each channel stays between 0.59 and 0.79, a pastel sheen. A saturated rainbow on a metal needs a film of higher index (an oxide), not oil.
- Over a lower-index dielectric substrate (water, 1.333) the same formula puts the first reflection peak of a 1.47 film at the quarter wave, $d = 550 / (4 \times 1.47)$ = 93.54 nm at 550 nm, the catalog's check of its row.

**The film drains.** A film left on a vertical surface thins under gravity; with no surface flow its thickness a distance $s$ down from where it was renewed, a time $t$ later, is $h = 2\sqrt{\mu s / (\rho g t)}$ [S57]. Under an acceleration the felt gravity $g_\text{eff}$ replaces $g$ and $s$ runs along it. So $h$ halves when $t$ is four times as long and grows by $\sqrt 2$ when $s$ doubles: the colour bands slide down the felt gravity and climb down the orders with time.

The kit evaluates no film in its shader: a dash reads the pre-built table `assets/clusters/kinetic_liquid_metal/prebuild/computed/oil_on_mercury_film.png` (thickness 0 to 1200 nm by $\cos\theta$, integrated over 380 to 780 nm with the CIE 1931 functions, computed by `tools/asset-forge/src/prebuild/` from this formula), or the three-channel form above, on the CPU.

### Multilayer stacks

For a dichroic filter or a multicoated lens (DichroicLouvre, ApertureNine). A stack of lossless layers $j$ of index $n_j$ and thickness $d_j$ between an incident medium $n_0$ and a substrate $n_s$ is solved by the characteristic (transfer) matrix [S15][S37]. In each layer Snell's law gives $\cos\theta_j$ (complex where the layer carries a decaying wave), the phase is $\delta_j = 2\pi n_j d_j \cos\theta_j / \lambda$, and the tilted admittance is $\eta_j = n_j\cos\theta_j$ for s light and $n_j / \cos\theta_j$ for p light. Then

$$\begin{bmatrix} B \\ C \end{bmatrix} = \prod_j \begin{bmatrix} \cos\delta_j & i\sin\delta_j/\eta_j \\ i\eta_j\sin\delta_j & \cos\delta_j \end{bmatrix} \begin{bmatrix} 1 \\ \eta_s \end{bmatrix}, \qquad R = \left|\frac{\eta_0 B - C}{\eta_0 B + C}\right|^2, \qquad T = \frac{4\,\eta_0\,\mathrm{Re}\,\eta_s}{|\eta_0 B + C|^2},$$

each polarisation separately, averaged for unpolarised light. $T$ comes from the matrix, not from $1 - R$, so $R + T = 1$ is a real check (tested to $10^{-12}$). One layer is the Airy film above (tested). The kit computes it in `f64` on the CPU (`optics::multilayer`, `Layer`, `quarter_wave_stack`, `multilayer_colours`): a dash bakes a table at load, there is no shader term. A 256-angle by 81-wavelength table of a 16-layer stack takes about 40 ms in a release build here.

Known values (all tested):
- **Quarter-wave mirror.** Each quarter-wave layer turns an admittance $Y$ into $n^2/Y$, so $\text{air}\,|\,(HL)^N\,|\,n_s$ presents $Y = (n_H/n_L)^{2N} n_s$ and $R = ((1 - Y)/(1 + Y))^2$ [S38]: 0.998704 for $N = 8$, $n_H$ 2.35, $n_L$ 1.46, $n_s$ 1.52 (DichroicLouvre's catalog row).
- **Anti-reflection.** Two quarter waves present $n_1^2 n_s / n_2^2$, which is zero when $n_2/n_1 = \sqrt{n_s/n_0}$: the V-coat. A half-wave layer is absent at its design wavelength, so a quarter-half-quarter coat (1.38 / 2.1 / 1.62 on 1.52) reflects there what its outer pair does, 0.24%, and stays below 1.2% from 430 to 670 nm with a mean of 0.17%, where one magnesium fluoride layer leaves 1.26% at best. Seven or more layers reach 0.1% to 0.2% [S39].
- **The angle shift.** A filter's band moves blue as it tilts, $\lambda_\theta = \lambda_0\sqrt{1 - (n_0\sin\theta / n_\text{eff})^2}$ [S38], with $n_\text{eff} = \sqrt{2/(n_H^{-2} + n_L^{-2})}$ = 1.7538 for the stack above, not $\sqrt{n_H n_L}$ (`stack_effective_index`, `angle_shifted_wavelength`): 527.2 nm at 30° and 503.3 nm at 45°, within a nanometre of the matrix's band centre. At 45° the p band (436.4 to 593.8 nm) is narrower than the s band.
- **Band width.** The first-order 8-pair mirror reflects above one half from 467 to 669 nm: a near-white mirror. At third order (each layer $3\lambda_0/(4n)$) the main band narrows to 519.2 to 584.7 nm, and its first side lobes peak at 0.507, just above one half, at 511.2 and 595.2 nm; read a band's 50% points from the main band, not from where the lobes cross.
- **Complements.** Since $R + T = 1$ at every wavelength and the colour integral is linear, the reflected and transmitted colours sum to the colour of a flat spectrum at every angle: the third-order stack at 550 nm reflects lime (hue about 94°) and transmits violet (about 290°).

## 10. Prism

A prism of apex angle $A$ turns a ray that meets its first face at $\theta_1$ by

$$\delta = \theta_1 + \theta_2 - A, \qquad \sin\theta_1 = n \sin\theta_1', \quad \theta_2' = A - \theta_1', \quad \sin\theta_2 = n \sin\theta_2'$$

(Snell's law at both faces.) It is least for the symmetric passage, where $n = \sin\frac{A + \delta}{2} / \sin\frac{A}{2}$: 37.18° for $A$ = 60°, $n$ = 1.5 (tested). Because $n$ depends on wavelength, so does $\delta$; that difference is the spectrum a prism throws. A cluster that splits colour by yaw or slip turns the prism (changes $\theta_1$) and evaluates $\delta(\lambda_c)$; it does not offset the channels by a made-up amount.

## 11. What this corrects

| Topic | Where | Before | Now |
|---|---|---|---|
| Index of refraction | Card P8-1 §1; `Glass::fresnel` comment; `glass_delta` | "$n$ = 1.52", called sapphire | Sapphire is 1.768 ($R_0$ = 0.0770). 1.52 is a crown glass ($R_0$ = 0.0426). One formula per material ([§1](#1-materials)) |
| Fresnel | Card P8-1 §1; `RESEARCH.md` "fresnel (r/R)^4 to 40/255" | Schlick quoted, then drawn as fixed white-to-cyan gradient stops; a ramp over edge distance | Exact Fresnel per pixel from the surface normal ([§3](#3-fresnel-reflectance)) |
| Refraction | `RESEARCH.md` "refraction uv·(1 − 0.03r²)"; `Glass::lens` | A fixed radial warp from the shape's centre | Snell's law through the thickness profile ([§4](#4-refraction-through-a-piece)) |
| Dispersion | `families/liquid-glass.md` "1.5 px chromatic split"; card P8-2 §8 | A fixed pixel offset, or one proportional to yaw | One index per channel from the dispersion formula ([§5](#5-dispersion)); prisms by [§10](#10-prism) |
| Tint | Tokens `glass.tintAlpha` 28 / 44 / 64 | A flat alpha | Beer-Lambert over the path length ([§6](#6-absorption)) |
| Specular | Card P8-1 §2 crown sheen; rim gradient | Painted gradients, not tied to the light | Environment reflection and a GGX lobe from the virtual light ([§7](#7-specular-light)) |
| Energy | Nowhere | Reflection plus transmission could exceed 1 | Conserved, and tested on the CPU and the GPU ([§8](#8-what-one-pixel-of-glass-shows)) |
| Coating tint | `RESEARCH.md` "AR rim tint `#7B6CFF`" | A guess | Thin-film interference; a quarter-wave MgF₂ coat on sapphire reflects a faint `#9E51FF` ([§9](#9-thin-film-coating)) |
| The plane under the piece | `shape.wgsl` `optic_glass`, 2026-11-27 to 2026-12-01 | Point-sampled, with $1/(-r_z)$ capped at 4: fragments of far drawing and dotted arcs in the bevel | Filtered over the pixel's footprint, no cap ([§7](#7-specular-light)) |
| Caustic and prism geometry | Card P8-1 §4, §5 | Octagon strokes and radial gradients | Not optics. They are layout, and belong to the cluster's design |

Card P8-1's values for stroke colours, gradient stops and sizes are withdrawn with it.

## 12. Corrected sci-fi equations

These belong to clusters that are built later. The equations are fixed here so those clusters start from tested maths (`optics.rs` has the functions).

### 12.1 Relativistic Doppler and beaming (`ChronoEventHorizon`, card P8-2 §2)

The card said the approaching side of the disk is "blueshifted and brightened" and gave no law. The law [S16]:

$$\mathcal D = \frac{1}{\gamma\,(1 - \beta\cos\theta)}, \qquad \gamma = \frac{1}{\sqrt{1 - \beta^2}}, \qquad \nu_{\text{obs}} = \mathcal D\,\nu_{\text{emit}}$$

$\beta$ is the speed over $c$ and $\theta$ the angle between the motion and the line of sight. $I_\nu / \nu^3$ is invariant, so a source with spectrum $S \propto \nu^{\alpha}$ appears brighter at a fixed frequency by

$$\frac{S_{\text{obs}}}{S_{\text{emit}}} = \mathcal D^{\,3 - \alpha}$$

Known values (tested): at $\beta$ = 0.5, $\mathcal D = \sqrt3$ approaching, $1/\sqrt3$ receding and $1/\gamma$ = 0.866 across the line of sight. With a flat spectrum the approaching side is 27 times brighter than the receding side.

Disk radii for a non-rotating black hole of mass $M$ [S17]: the photon sphere is at $3GM/c^2$ and the innermost stable circular orbit, the disk's inner edge, at $6GM/c^2$.

The card's "Einstein ring" formula $r(\theta) = R\,(1 + 0.18\,G_{\text{lat}}\cos(\theta - \beta) + 0.12\sin 2\theta)$ is not gravitational lensing. It is an art-directed wobble and must be labelled as that, or dropped.

### 12.2 Chladni figures (`CymaticResonanceField`, card P8-2 §6)

The card set the mode numbers to real values, `n = rpm / 1200` and `m = speed / 40`. Standing waves on a plate exist only for integer modes, each at its own frequency.

- **Square plate fixed at its centre** [S18], integers $m \ne n$: sand collects where $\cos\frac{n\pi x}{L}\cos\frac{m\pi y}{L} - \cos\frac{m\pi x}{L}\cos\frac{n\pi y}{L} = 0$. For $m = n$ the expression is zero everywhere and gives no figure (tested).
- **Which mode sounds.** A simply supported rectangular plate $a \times b$ has modes $\sin\frac{m\pi x}{a}\sin\frac{n\pi y}{b}$ at $\omega_{mn} = \pi^2\bigl(\frac{m^2}{a^2} + \frac{n^2}{b^2}\bigr)\sqrt{D / 2\rho h}$ [S19]. On a square plate the frequencies run as $m^2 + n^2$: mode (2,1) is 2.5 times mode (1,1) (tested).
- **Round plate** [S20]: Chladni's law, $f = C\,(m + 2n)^p$ with $m$ nodal diameters, $n$ nodal circles and $p \approx 2$ for a flat plate. Rings and lobes belong to round plates, where the shapes are Bessel functions; a square plate has no "2, 4 and 8-lobe rings".

So the cluster drives the plate at the engine's firing frequency, picks the integer mode whose $\omega_{mn}$ is nearest, and cross-fades to the next mode as the frequency passes between them.

### 12.3 Schwarzschild null geodesics and Keplerian shear (`ChronoEventHorizon`)

In Schwarzschild units $r_s = 2GM/c^2 = 1$ and $u = r_s/r$, a photon with impact parameter $b$ obeys the null geodesic orbit equation [S50][S51][S52]:

$$\left(\frac{du}{d\phi}\right)^2 = \frac{1}{b^2} - u^2(1 - u)$$

- **Photon sphere and critical impact parameter:** $r_{\text{ph}} = 1.5\,r_s$ gives the critical impact parameter
  $$b_c = \frac{r_{\text{ph}}}{\sqrt{1 - r_s/r_{\text{ph}}}} = \frac{3\sqrt{3}}{2}\,r_s \approx 2.598076\,r_s$$
- **Total deflection angle $\alpha(b)$ for $b > b_c$:** with periapsis $u_0 \in (0, 2/3)$ solving $1/b^2 = u_0^2(1 - u_0)$, substituting $u = u_0(1 - t^2)$ removes the turning-point square-root singularity:
  $$\alpha(b) = 2\int_0^1 \frac{2\sqrt{u_0}\,dt}{\sqrt{(u_0 + u) - (u_0^2 + u_0 u + u^2)}} - \pi$$
  As $b \to b_c^+$, $\alpha(b)$ follows the strong-field logarithmic asymptote $\alpha + \ln(b/b_c - 1) \to -0.4002$ [S51].
- **Direct vs turning-ray image lookup (`schwarzschild_image_table`):** for an emitter at radius $r \ge 3\,r_s$ (ISCO) and sky deflection angle $\psi \in [0, 2\pi]$, the turning boundary is $b_{\text{turn}}(r) = r/\sqrt{1 - r_s/r}$ with turning sweep $\psi_{\text{turn}}(r) = \int_0^{1/r} \frac{du}{\sqrt{1/b_{\text{turn}}^2 - u^2(1-u)}}$. Rays with $\psi \le \psi_{\text{turn}}(r)$ are direct ($\int_0^{1/r} d\phi = \psi$, $b \in (0, b_{\text{turn}})$); rays with $\psi > \psi_{\text{turn}}(r)$ pass periapsis ($2\int_0^{u_0} d\phi - \int_0^{1/r} d\phi = \psi$, $b \in (b_c, b_{\text{turn}})$). Primary image solves at $\psi$, secondary image at $2\pi - \psi$ (wrapping around the far side). At $i = 78^\circ$ ($\psi = 168^\circ$ far, $12^\circ$ near), primary images are $b/r_s = 3.354$ at $r = 3\,r_s$ and $6.753$ at $r = 12\,r_s$.
- **Keplerian differential shear:** $\Omega(r) = \sqrt{GM/r^3} \propto r^{-3/2}$, so relative to the ISCO at $3\,r_s$,
  $$\frac{\Omega(r)}{\Omega_{\text{ISCO}}} = \left(\frac{r}{3\,r_s}\right)^{-3/2}$$
  which gives $1/8$ ($0.125$) at $r = 12\,r_s$.

### 12.4 Young–Laplace sessile macrodrop profile (`LiquidMorph`)

An axisymmetric sessile drop at equilibrium contact angle $\theta_c$ and Bond number $Bo = \Delta\rho\,g\,R_0^2 / \gamma = (R_0/\ell_c)^2$ (with apex radius $R_0$ and capillary length $\ell_c = \sqrt{\gamma / (\Delta\rho\,g)}$) satisfies the Bashforth–Adams / Young–Laplace meridian ODE along arc length $s$ from the apex ($z \ge 0$ downward) [S53][S54][S55]:

$$\frac{dx}{ds} = \cos\phi, \qquad \frac{dz}{ds} = \sin\phi, \qquad \frac{d\phi}{ds} = 2 + Bo\,z - \frac{\sin\phi}{x}$$

In capillary-length units ($\tilde x = x/\ell_c$, $\tilde z = z/\ell_c$, $\tilde\kappa_0 = 2/\sqrt{Bo}$), $d\phi/d\tilde s = \tilde\kappa_0 + \tilde z - \sin\phi/\tilde x$ stays nonsingular for large flat puddles ($\tilde\kappa_0 \to 0$). The $0/0$ apex singularity $\sin\phi/x$ at $s = 0$ is regularized by a 2nd-order Taylor start at $s_0 = 10^{-6}$: $(x_0, z_0, \phi_0) = (s_0, \tfrac12 s_0^2, s_0)$ in $R_0$ units, or $(s_0, \tfrac14 \tilde\kappa_0 s_0^2, \tfrac12 \tilde\kappa_0 s_0)$ in $\ell_c$ units, integrated until $\phi = \theta_c$. In the spherical-cap limit ($Bo \to 0, \theta_c = 90^\circ$), $x_{\text{base}}/R_0 \to 1$ and $h/R_0 \to 1$; for gravity-flattened axisymmetric puddles ($\tilde\kappa_0 \to 0$), $h/\ell_c$ converges toward $2\sin(\theta_c/2)$ ($\sqrt{2}$ at $90^\circ$) from above.

## 13. Tests

All in `crates/fh6-kit/src/optics.rs` unless a file is named.

| Equation | Test | Known value it checks |
|---|---|---|
| §1 materials | `sapphire_is_not_crown_glass` | $n_d$, $V_d$, $R_0$ of all three materials against their catalogues |
| §1 Cauchy | `cauchy_from_abbe_reproduces_the_catalogue_lines` | $n_d$ and $V_d$ exactly; within 0.001 of Sellmeier |
| §2 profile | `hemisphere_profile` | A radius-50 sphere: height 40 and normal (0.6, 0, 0.8) at 20 in |
| §2 smooth union | `shape.rs`: `smooth_union_properties`, `two_outlines_touch_at_the_stated_blend_length` | Order independence, never above the plain union, bounded by $k \ln N$; two fronts meet at $k = g / (2 \ln 2)$ |
| §2 surface waves | `a_ripple_is_a_packet_with_the_stated_slope`; `tests/glass_gpu.rs`: `a_ripple_bends_only_where_it_stands` | The slope is the derivative of the height; still three wavelengths away; the shader's displaced ramp against Snell's law within 0.012 |
| §2 standing waves | `symmetric_waves_keep_their_rotational_symmetry`, `standing_wave_gradient_is_the_derivative_of_the_height`, `the_still_zone_pins_the_centre`, `zero_amplitude_is_a_still_surface`; `tests/glass_gpu.rs`: `standing_waves_bend_by_their_exact_slope`, `still_standing_waves_are_the_still_surface` | 2, 3 and 6 waves unchanged by 90°, 60° and 30° turns; gradient and second derivatives against central differences within 1e-4; zero height and slope inside the still radius, a $C^1$ ease; the shader's displaced ramp against Snell's law within 0.012; zero amplitude or a whole-piece still zone writes the flat piece's exact pixels, glass and metal |
| §3 Fresnel | `fresnel_known_values`, `fresnel_matches_the_sine_tangent_form` | 4% at $n$ = 1.5; Brewster's angle; total internal reflection; the sine-tangent form |
| §3 Schlick | `schlick_stays_within_its_stated_error` | Within 0.04 of exact |
| §3 conductors | `mercury_from_its_permittivity`, `conductor_fresnel_limits_and_its_real_form`, `metal_tables_interpolate_and_clamp`, `gold_aluminium_and_ferrofluid_constants_and_limits`; `tests/glass_gpu.rs`: `a_metal_reflects_by_its_complex_fresnel` | $n$ 1.485, $k$ 4.546 from $\varepsilon$; $R_0$ 0.779 from $\varepsilon$ and from the table; Gold $R_0(611/549/464) = 0.9240 / 0.7882 / 0.4039$; Aluminium $R_0 \approx 0.9154$ achromatic; Ferrofluid $R_0 \approx 0.0480$; grazing $\to 1$; the real form |
| §4 Snell | `refraction_obeys_snell` | $\eta\sin\theta_t = \sin\theta_i$; reversibility; the critical angle |
| §4 contact model | `a_hemisphere_on_a_page_magnifies_by_its_index`, `the_flat_top_shows_what_is_under_it_unbent` | 1.77× magnification; zero displacement under the flat top; $b\sqrt{\eta^2 - 1}$ at the rim |
| §4 contact magnifier | `contact_magnifier_law_known_values`, `a_traced_magnifier_matches_the_law`, `the_flattest_field_and_the_fold`, `a_sliding_lens_runs_its_image_backwards`; `tests/glass_gpu.rs`: `a_contact_magnifier_magnifies_by_its_law` | $n$ at $t = R$, $n^2$ = 3.1265 at the aplanatic depth, ×2.5 at $t/R$ 1.3811, no virtual image past $n/(n-1)$; the pilot dome 1.133; the traced `Profile::magnifier` from ×1.15 to ×3 matches the law at the centre; ×2.5 within 2.5% to $0.8R$ and no fold, ×2.8 folds at 0.98 to 0.99 $R$, ×$n^2$ at 0.90 to 0.91 $R$; the rim rule; image velocity $(1 - m)v$; the shader's ×2.5 loupe against the trace within 0.012 out to $0.7R$ |
| §1 PMMA | `pmma_is_the_catalogued_acrylic` | $n_d$ 1.4906, $V_d$ 53.15, $n_F$, $n_C$ and the three channel indices within 5e-5; $R_0$ 0.0388 |
| §4 light guides | `an_edge_lit_slab_traps_its_light_and_lets_the_etch_take_it` | $\theta_c$ 42.155° and 42.14°; trapping above $\sqrt2$ only; uniform etch at the top of 500 px for $\lambda$ 480 / 600 / 640 (0.353 / 0.435 / 0.458) and $B(0) = 1/\lambda$; the 70% floor at 214 px; graded flux 1, 0.8, 0.5, 0.2, 0.002 with $B$ 0.002 throughout; capped $B$ 0.001905 and top escape 4.76% and 0.99%; the stepped law conserves light and glows evenly; mixing 5.53 and 22.1 px; far-edge exit 92.1%, 96.1% head-on |
| §4 fibres | `a_fibre_accepts_its_cone_and_leaks_at_tight_bends` | NA 0.24249 and 14.033°, 9.430° inside and the wall at the critical angle; NA 0.510 and 30.66°; leak-free bends 147.0 and 32.11; spreads 1.37% and 6.43%; side glow 4.64e-4 per px; the bend-loss model against a 400,000-ray table within 0.004 at five radii, both pairs |
| §5 dispersion | `index_falls_with_wavelength_in_the_visible`, `channel_wavelengths_are_the_srgb_dominant_wavelengths` | Blue > green > red; 611, 549 and 464 nm within 2 nm |
| §5 colour | `colour_matching_fit_and_matrix` | Equal-energy white has $X = Y = Z$; D65 maps to (1, 1, 1) |
| §6 absorption | `beer_lambert` | 0.5 at the reference depth, 0.25 at twice it |
| §7 GGX | `ggx_is_normalised`, `ggx_lobe_never_reflects_more_than_arrives` | $\int D\cos\theta\,d\omega = 1$; albedo ≤ 1 |
| §7 pixel footprint | `the_normal_turns_at_the_profile_curvature`, `the_footprint_filter_widens_and_clamps` | $-1/(Rs	heta)$ on a sphere and the finite difference of the normal on four profiles; $sigma^2 = 1/2pi$, the clamp at 0.18 |
| §7 ring light | `paint.rs`: `a_ring_light_lights_its_cone_and_its_arc`, `a_ring_light_keeps_its_light_under_any_footprint`, `a_soft_ring_rolls_its_edges_off_and_keeps_its_light`, `a_ring_base_glows_over_the_whole_ring_and_only_on_it`; `scene.rs`: `fingerprint_follows_the_standing_waves_record`; `tests/glass_gpu.rs`: `a_ring_light_shows_where_a_facet_mirrors_it` | Lit on the cone and inside the arc only, half lit at an arc's end, an arc through 3 o'clock, a whole turn is the full ring, an empty or reversed arc is dark; the band integrates to $w$ within 0.2% and peaks at $\min(1, w/2s)$ for footprints of 0° to 12°; the arc changes the frame; on a mercury dome the ring adds $F_c L_c$ within 0.01 where the dome tilts $\alpha/2$ towards a lit azimuth and nothing elsewhere; a flat mirror and an empty arc are unchanged pixel for pixel; the waves sharing its record draw unchanged |
| §7 brushed metal | `anisotropic_ggx_is_normalised_and_reduces_to_the_isotropic_lobe`, `a_brushed_lobe_stretches_across_the_grooves`; `tests/glass_gpu.rs`: `a_brushed_metal_lobe_follows_its_grooves` | $\int D\cos\theta_h\,d\omega = 1$ within 0.5% for three roughness pairs; equal roughnesses give the isotropic $D$ and $\Lambda$; 0.1857 and 0.0436 from 0.3 and 0.85, half maximum at 6.98° across and 1.61° along; albedo ≤ 1; the groove frame on a tilted surface; on flat mercury the shader's lobe within 3% for grooves fixed, concentric, radial and along the outline (by two edges and on the level top), the rough way over 20 times the bright |
| §7 the plane under the piece | `the_mirrored_plane_reach_and_its_footprint`; `tests/glass_gpu.rs`: `far_content_mirrored_in_the_bevel_is_filtered_not_point_sampled`, `a_uniform_plane_mirrored_in_the_bevel_is_the_plane` | $D$ on a hemisphere against $(h + b)\tan(2\theta - 90°)^{-1}$; 0 at the rim, none inside 45°, the footprint finite half a pixel in and growing towards 45°; a 2 px move of a bar 80 px out changes no bevel pixel by more than 0.01 (0.117 when point-sampled), its mirror at most 0.05 and its total light within 15%, nothing past the outline; over a uniform plane the bevel shows the plane within 0.012 |
| §7 key light on the GPU | `tests/glass_gpu.rs`: `highlights_follow_the_light` | The highlight sits where the half vector meets the normal and moves with the light |
| §8 conservation | `reflection_plus_transmission_is_one`; `tests/glass_gpu.rs` | $R + T = 1$ at every angle; invisible glass in a uniform field |
| §9 thin film | `thin_film_known_values`, `a_quarter_wave_coating_reflects_purple_not_a_guessed_hex` | 0, 1.26% and the bare interface; the slab closed form; green is the minimum |
| §9 multilayer stacks | `a_quarter_wave_mirror_matches_its_closed_form`, `a_stack_conserves_energy_and_one_layer_is_the_airy_film`, `anti_reflection_designs_reach_their_zeros`, `a_dichroic_band_shifts_blue_with_angle`, `a_dichroic_reflects_and_transmits_complements` | $R$ for $N$ = 1 to 10 against the closed form to $10^{-12}$ and 0.998704 at $N = 8$; $R + T = 1$ to $10^{-12}$ over 380 to 780 nm, 0° to 85° and both polarisations, total reflection past the critical angle; one layer is the Airy film; the bare interface; the V-coat's zero; the absentee half wave; the broadband coat below 1.2%; $n_\text{eff}$ 1.7538 and the band centre at 30° and 45° within 1 nm; first-order band 467 to 669 nm, third-order 519.2 to 584.7 nm and its lobes; the p band at 45°; complementary colours within $10^{-5}$ |
| §10 prism | `prism_minimum_deviation` | 37.18° for 60° and $n$ = 1.5 |
| §12.1 Doppler | `doppler_beaming_known_values` | $\sqrt3$, $1/\sqrt3$, 0.866; the 27:1 ratio |
| §12.2 plates | `plate_modes` | 2.5 and 4 times the fundamental; no figure for $m = n$ |
| §12.3 Schwarzschild & Keplerian | `schwarzschild_deflection_and_keplerian_shear` | $b_c = 3\sqrt3/2 = 2.598076$, $\alpha(100/10/3)$, strong-field $-0.4002$, $i = 78^\circ$ primary/secondary impacts ($3.354, 6.753$), $\Omega(12)/\Omega(3) = 1/8$ |
| §12.4 Young–Laplace | `young_laplace_sessile_drop_limits` | $Bo = 10^{-4}$ spherical-cap $(1.0, 1.0)$, $Bo = 1.0$ $(0.88529, 0.76671)$, $Bo = 10.0$ $(0.60808, 0.39074)$, $\tilde\kappa_0 = 10^{-8}$ puddle $h/\ell_c = 1.4442$ |

## 14. Sources

Read on 2026-11-27. Where a page's text extraction dropped Greek letters or fraction bars, the equation was restored to its standard form and then pinned by the test in §13.

- **[S1]** I. H. Malitson and M. J. Dodge, "Refractive index and birefringence of synthetic sapphire", J. Opt. Soc. Am. 62, 1405 (1972); formula from M. J. Dodge, Handbook of Laser Science and Technology vol. IV (CRC Press, 1986), p. 30. Via https://refractiveindex.info/?shelf=main&book=Al2O3&page=Malitson-o
- **[S2]** SCHOTT optical glass catalogue, N-BK7 (Zemax catalogue 2017-01-20b). Via https://refractiveindex.info/?shelf=specs&book=SCHOTT-optical&page=N-BK7
- **[S3]** I. H. Malitson, "Interspecimen comparison of the refractive index of fused silica", J. Opt. Soc. Am. 55, 1205–1208 (1965). Via https://refractiveindex.info/?shelf=glass&book=fused_silica&page=Malitson
- **[S4]** "Abbe number", https://en.wikipedia.org/wiki/Abbe_number (definition and the d, F, C wavelengths).
- **[S5]** "Sapphire", https://en.wikipedia.org/wiki/Sapphire (optical properties: $n_\omega$ 1.768–1.772, $n_\varepsilon$ 1.760–1.763, birefringence 0.008, Abbe number 72.2).
- **[S6]** "Cauchy's equation", https://en.wikipedia.org/wiki/Cauchy%27s_equation
- **[S7]** M. Pharr, W. Jakob and G. Humphreys, Physically Based Rendering, 4th ed., §9.3 "Specular reflection and transmission" (eqs. 9.1 to 9.7). https://pbr-book.org/4ed/Reflection_Models/Specular_Reflection_and_Transmission
- **[S8]** C. Schlick, "An inexpensive BRDF model for physically-based rendering", Computer Graphics Forum 13(3), 233–246 (1994).
- **[S9]** B. Walter, S. R. Marschner, H. Li and K. E. Torrance, "Microfacet models for refraction through rough surfaces", Eurographics Symposium on Rendering 2007 (eqs. 16, 20 to 22, 33, 34, 40; the invariance of radiance over $\eta^2$ is in §4.2). https://www.cs.cornell.edu/~srm/publications/EGSR07-btdf.pdf
- **[S10]** C. Wyman, P.-P. Sloan and P. Shirley, "Simple analytic approximations to the CIE XYZ color matching functions", Journal of Computer Graphics Techniques 2(2), 2013 (table 1, listing 1). https://jcgt.org/published/0002/02/01/
- **[S11]** "sRGB", https://en.wikipedia.org/wiki/SRGB (IEC 61966-2-1 matrix, primaries and D65 white).
- **[S12]** Physically Based Rendering, 4th ed., §11.2 "Transmittance" (eqs. 11.5 to 11.7).
- **[S13]** Physically Based Rendering, 4th ed., §9.6 "Roughness using microfacet theory" (eqs. 9.15, 9.16, 9.19 to 9.22, 9.33).
- **[S14]** "Anti-reflective coating", https://en.wikipedia.org/wiki/Anti-reflective_coating (quarter-wave condition, ideal index, magnesium fluoride on crown glass); "Thin-film interference", https://en.wikipedia.org/wiki/Thin-film_interference (path difference $2 n d \cos\theta$ and the half-wave rule).
- **[S15]** "Transfer-matrix method (optics)", https://en.wikipedia.org/wiki/Transfer-matrix_method_(optics) (reflection of a slab in air), which cites Born and Wolf, Principles of Optics. The Airy form in §9 is the sum of that geometric series for one film; the tests tie it to the page's closed form.
- **[S16]** "Relativistic beaming", https://en.wikipedia.org/wiki/Relativistic_beaming (Doppler factor; $S_o = S_e\,\mathcal D^{3-\alpha}$, cited there to Peacock 2012); "Relativistic Doppler effect", https://en.wikipedia.org/wiki/Relativistic_Doppler_effect
- **[S17]** "Photon sphere", https://en.wikipedia.org/wiki/Photon_sphere; "Innermost stable circular orbit", https://en.wikipedia.org/wiki/Innermost_stable_circular_orbit
- **[S18]** P. Bourke, "Chladni plate interference surfaces", http://paulbourke.net/geometry/chladni/
- **[S19]** "Vibration of plates", https://en.wikipedia.org/wiki/Vibration_of_plates (Kirchhoff-Love plate; simply supported rectangular plate).
- **[S20]** "Chladni's law", https://en.wikipedia.org/wiki/Chladni%27s_law (cites Rossing and Fletcher, Principles of Vibration and Sound, 2004).
- **[S21]** F. Hunter, S. Biver and P. Fuqua, *Light: Science & Magic*, chapter 7, "The Case of the Disappearing Glass" (bright-field and dark-field lighting: glass is defined by dark lines on a light ground or light lines on a dark ground). Contents via https://www.oreilly.com/library/view/light-science-and/9780240808192/13_Chapter7.xhtml
- **[S22]** Y. Tokuyoshi and A. S. Kaplanyan, "Stable Geometric Specular Antialiasing with Projected-Space NDF Filtering", Journal of Computer Graphics Techniques 10(2), 2021, https://www.jcgt.org/published/0010/02/02/ (listing 5: isotropic filtering from the normal's screen derivatives; appendix B: $sigma^2 = 1/2pi$; equation 10: the clamp 0.18, from A. S. Kaplanyan, S. Hill, A. Patney and A. Lefohn, "Filtering Distributions of Normals for Shading Antialiasing", HPG 2016).
- **[S23]** G. M. Hale and M. R. Querry, "Optical constants of water in the 200-nm to 200-µm wavelength region", Appl. Opt. 12, 555-563 (1973), https://doi.org/10.1364/AO.12.000555. Table for liquid water at 25 °C via https://refractiveindex.info/?shelf=main&book=H2O&page=Hale (the record `database/data/main/H2O/nk/Hale.yml`): n = 1.339 at 0.400 µm, 1.337 at 0.450, 1.333 at 0.550 and 0.575, 1.332 at 0.600, 1.331 at 0.700.
- **[S24]** A. H. Barr, "Superquadrics and angle-preserving transformations", IEEE Computer Graphics and Applications 1(1), 11-23 (1981), https://doi.org/10.1109/MCG.1981.1673799.
- **[S25]** I. Quilez, "Smooth minimum", https://iquilezles.org/articles/smin/ (the exponential smooth minimum, $-k \log_2(2^{-a/k} + 2^{-b/k})$; the form above uses the natural logarithm, which only rescales $k$).
- **[S26]** D. Gabor, "Theory of communication. Part 1: The analysis of information", Journal of the Institution of Electrical Engineers, Part III, 93(26), 429-441 (1946), https://doi.org/10.1049/ji-3-2.1946.0074 (harmonic oscillations modulated by a Gaussian "probability pulse").
- **[S27]** H. Lamb, *Hydrodynamics*, 6th edition, Cambridge University Press (1932), chapter IX, "Surface waves" (pp. 363-475), which treats the waves that spread from a local disturbance (the Cauchy-Poisson problem).
- **[S28]** E. Hecht, *Optics*, 5th edition, Pearson (2017), chapter 5, refraction at a spherical surface: a surface of radius $R$ from air into a medium of index $n$ brings parallel light to a focus $nR/(n - 1)$ behind it.

- **[S29]** SCHOTT, "BOROFLOAT® technical details", optical data (reference values): refraction index $n_d$ (587.6 nm) 1.47140, dispersion $n_F - n_C$ 71.4 × 10⁻⁴; density 2.23 g/cm³ at 25 °C. https://www.schott.com/en-gb/products/borofloat/technical-details (read 2026-11-28).
- **[S30]** H. Arakawa, T. Inagaki and M. W. Williams, "Optical properties of metals by spectroscopic ellipsometry", Surface Science 96, 248 (1980), quoting the liquid-mercury permittivity of R. S. Smith and R. R. Stromberg, J. Opt. Soc. Am. 56, 1539 (1966). https://www.osti.gov/servlets/purl/6018359 (read 2026-11-28).

- **[S31]** T. Inagaki, E. T. Arakawa and M. W. Williams, "Optical properties of liquid mercury", Physical Review B 23, 5246 (1981), https://doi.org/10.1103/PhysRevB.23.5246; the $n$, $k$ table as published in the refractiveindex.info database (CC0), https://refractiveindex.info/?shelf=main&book=Hg&page=Inagaki (read 2026-11-28).
- **[S32]** P. B. Johnson and R. W. Christy, "Optical constants of transition metals: Ti, V, Cr, Mn, Fe, Co, Ni, and Pd", Physical Review B 9, 5056 (1974), https://doi.org/10.1103/PhysRevB.9.5056; the $n$, $k$ table as published in the refractiveindex.info database (CC0), https://refractiveindex.info/?shelf=main&book=Cr&page=Johnson (read 2026-11-28).
- **[S33]** M. Faraday, "On a peculiar class of acoustical figures; and on certain forms assumed by groups of particles upon vibrating elastic surfaces", Philosophical Transactions of the Royal Society 121, 299-340 (1831), https://doi.org/10.1098/rstl.1831.0018 (the waves at half the driving frequency); W. S. Edwards and S. Fauve, "Patterns and quasi-patterns in the Faraday experiment", Journal of Fluid Mechanics 278, 123-148 (1994), https://doi.org/10.1017/S0022112094003642 (squares, hexagons and the twelve-fold quasi-pattern as sums of standing plane waves of one wavenumber).

- **[S34]** Wikipedia, "Dome magnifier" (a plano-convex lens whose flat face lies on the page, 1.8× to 6×), https://en.wikipedia.org/wiki/Dome_magnifier, and "Reading stone" (an approximately hemispherical lens placed over text), https://en.wikipedia.org/wiki/Reading_stone (read 2026-11-28 by the VernierLoupe research, `crates/fh6-clusters/src/clusters/vernier_loupe/RESEARCH.md`).
- **[S35]** M. Born and E. Wolf, *Principles of Optics*, 7th edition, Cambridge University Press (1999), chapter 4, "Geometrical theory of optical imaging": the aplanatic points of a refracting sphere (an object $R/n$ beyond the centre is imaged free of spherical aberration at $nR$). Cited for the form of the result; the section number was not checked.

- **[S36]** A. Kudrolli and J. P. Gollub, "Patterns and spatiotemporal chaos in parametrically forced surface waves: a systematic survey at large aspect ratio", Physica D 97, 133-154 (1996), §3 (the ring of lamps round the dish, the camera on its axis; the 4.2° slope comes from a summary and is not verified on the kept pages), https://pdodds.w3.uvm.edu/files/papers/others/1996/kudrolli1996b.pdf (as read by the FaradayMandala research); Edwards and Fauve [S33] §3 for their ring of 30 lamps (from a summary, not verified: their PDF could not be read).

- **[S37]** H. A. Macleod, *Thin-Film Optical Filters*, 4th edition, CRC Press (2010), the characteristic matrix of a thin film and of an assembly of films, with tilted admittances for s and p light. Cited for the form of the method; the chapter number was not checked.
- **[S38]** "Distributed Bragg reflector", https://en.wikipedia.org/wiki/Distributed_Bragg_reflector (the quarter-wave stack's reflectance, "approximately", and its band width, citing Sheppard 1995); Edmund Optics, "Optical Filter Orientation", https://www.edmundoptics.com/knowledge-center/application-notes/optics/optical-filter-orientation/ (equation 1, the angle shift). Both as read by the DichroicLouvre research, `crates/fh6-clusters/src/clusters/dichroic_louvre/RESEARCH.md` §4 (2026-11-28).
- **[S39]** K. Blahnik and B. Voelker, "About the reduction of reflections for camera lenses", ZEISS (2016), https://lenspire.zeiss.com/photo/app/uploads/2022/02/technical-article-about-the-reduction-of-reflections-for-camera-lenses.pdf (a single MgF₂ layer leaves about 1.3% on BK7, seven or more layers 0.1% to 0.2%), as read by the ApertureNine research (2026-11-28).

- **[S40]** M. Pharr, W. Jakob and G. Humphreys, *Physically Based Rendering: From Theory to Implementation*, 4th edition (2023), §9.6 "Roughness using microfacet theory", https://pbr-book.org/4ed/Reflection_Models/Roughness_Using_Microfacet_Theory (the anisotropic Trowbridge-Reitz distribution and its $\Lambda$), as read by the BionicSpaceframe research, `crates/fh6-clusters/src/clusters/bionic_spaceframe/RESEARCH.md` §4.3 (2026-11-28).

- **[S41]** N. Sultanova, S. Kasarova and I. Nikolov, "Dispersion properties of optical polymers", Acta Physica Polonica A 116, 585-587 (2009), as tabulated by refractiveindex.info (PMMA, Sultanova, 20 °C, one-term Sellmeier), read by the LumenEtch research, `crates/fh6-clusters/src/clusters/lumen_etch/RESEARCH.md` §4.1 (2026-11-28).
- **[S42]** M. McLamb et al., arXiv 1909.12955 (2019), the light-guide extraction rule (each region takes a growing share of what is left; their printed Eq. 5 drops a sign), and US patent 6,481,131, "LED illuminated plaque" (2002), for the edge-lit engraved slab; both as read by the LumenEtch research.
- **[S43]** Wikipedia, "Numerical aperture", fibre-optics section, https://en.wikipedia.org/wiki/Numerical_aperture (citing the RP Photonics entry), and the Fiber Optic Association's guide (light leaves the tip in the NA cone; side-glow fibre scatters on purpose); as read by the FibreOpticCorona research, `crates/fh6-clusters/src/clusters/fibre_optic_corona/RESEARCH.md` §4 (2026-11-28).
- **[S44]** R. Paschotta, "Bend losses", RP Photonics Encyclopedia, https://www.rp-photonics.com/bend_losses.html, and C. P. Achenbach and J. H. Cobb, arXiv nucl-ex/0606024 (ray-traced loss in curved multimode fibres, under 10% beyond 65 fibre radii); the 2D meridional model and its table are the FibreOpticCorona research's (§4.3), reproduced here by exact integration.
- **[S45]** P. B. Johnson and R. W. Christy, "Optical constants of the noble metals", Physical Review B 6, 4370–4379 (1972), https://doi.org/10.1103/PhysRevB.6.4370; the $n$, $k$ table as published in the refractiveindex.info database (CC0, `database/data/main/Au/nk/Johnson.yml`).
- **[S46]** A. D. Rakić, "Algorithm for the determination of intrinsic optical constants of metal films: application to aluminum", Applied Optics 34, 4755–4767 (1995), https://doi.org/10.1364/AO.34.004755; the $n$, $k$ table as published in the refractiveindex.info database (CC0, `database/data/main/Al/nk/Rakic.yml`).
- **[S47]** C. V. Yerin, V. I. Lykhmanova and M. V. Yerina, "Spectral dependences of the complex refractive index of concentrated magnetic fluids", Magnetohydrodynamics 54(1/2), 157–162 (2018), https://doi.org/10.22364/mhd.54.1-2.28; and C. V. Yerin, M. V. Lykhmanova and M. V. Erina, EPJ Web of Conferences 185, 09007 (2018), https://doi.org/10.1051/epjconf/201818509007 (Maxwell–Garnett EMA for concentrated $\mathrm{Fe_3O_4}$ ferrofluids).
- **[S48]** S. H. Jones, M. D. King and A. D. Ward, Chem. Commun. 51, 4914–4917 (2015), https://doi.org/10.1039/C4CC09835H (`database/data/organic/C18H34O2 - oleic acid/nk/Jones.yml`, CC0).
- **[S49]** M. R. Querry, *Optical Constants*, Contractor Report CRDC-CR-85034 (1985), via refractiveindex.info (`database/data/main/Fe3O4/nk/Querry.yml`, CC0).
- **[S50]** J.-P. Luminet, "Image of a spherical black hole with thin accretion disk", Astronomy & Astrophysics 75, 228–235 (1979).
- **[S51]** V. Bozza, "Gravitational lensing in the strong field limit", Physical Review D 66, 103001 (2002), arXiv:gr-qc/0208075.
- **[S52]** O. James, E. von Tunzelmann, P. Franklin and K. S. Thorne, "Gravitational lensing by spinning black holes in astrophysics, and in the movie Interstellar", Class. Quantum Grav. 32, 065001 (2015), arXiv:1502.03808.
- **[S53]** T. Young, "An essay on the cohesion of fluids", Phil. Trans. R. Soc. 95, 65–87 (1805); P.-S. Laplace, *Mécanique Céleste*, Supplément au dixième livre (1806).
- **[S54]** F. Bashforth and J. C. Adams, *An Attempt to Test the Theories of Capillary Action*, Cambridge University Press (1883).
- **[S55]** P.-G. de Gennes, F. Brochard-Wyart and D. Quéré, *Capillarity and Wetting Phenomena: Drops, Bubbles, Pearls, Waves*, Springer (2004), Chapter 2.
- **[S56]** M. Born and E. Wolf, *Principles of Optics*, 7th edition, Cambridge University Press (1999), the reflection of a thin film on an absorbing substrate (the Airy sum with a complex substrate index); O. S. Heavens, *Optical Properties of Thin Solid Films*, Butterworths (1955), for the same form. Cited for the form; the section numbers were not checked. Read by the KineticLiquidMetal research (2026-11-28), whose figure 02 evaluates it.
- **[S57]** Mysels (1959), the rigid-surface drainage law $\partial h/\partial t = -(\rho g/4\mu)\,h^2\,\partial h/\partial z$, whose solution is $h = 2\sqrt{\mu z/(\rho g t)}$, as quoted by Aurégan and Deike, "Drainage and lifetime of thin liquid films", arXiv 2411.03908, §4, read by the KineticLiquidMetal research.

- **[S58]** G. G. Stokes, "On the intensity of the light reflected from or transmitted through a pile of plates", Proc. R. Soc. Lond. 11, 545-556 (1862); Y. Lu, C. Miniatura and B.-G. Englert, "Average transmission probability of a random stack", arXiv 0907.5557 (2009), eq. 4, https://ar5iv.labs.arxiv.org/html/0907.5557; as read by the VisionPetals research, `crates/fh6-clusters/src/clusters/vision_petals/RESEARCH.md` §4 and §12 (2026-11-28 and 2026-11-29).

[S24] to [S28] are cited for the form of a function, not for a number. Their bibliographic records were checked on 2026-11-27 (for [S27], its chapter and pages, not its text).
