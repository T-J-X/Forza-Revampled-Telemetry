// fh6-kit ribbons (ribbon.rs, `Painter::ribbon`): a strip of an image laid along a path. Every
// instance is the quad from one cross-section to the next and reads both of them, so neighbours
// are given the same two corners and leave no seam. Bindings and outputs are shape.wgsl's.

// The head of `Globals` (renderer.rs).
struct Globals {
    target_size: vec2<f32>,
    work_origin: vec2<f32>,
    work_size: vec2<f32>,
};

struct Clip {
    rect: vec4<f32>,
    params: vec4<f32>,
};

@group(0) @binding(0) var<uniform> g: Globals;
@group(0) @binding(2) var<storage, read> clips: array<Clip>;
@group(0) @binding(10) var samp_aniso: sampler;
@group(1) @binding(0) var image: texture_2d<f32>;

// How far (pixels) each end is moved outwards, so that the soft edge has pixels (ribbon.rs
// `WIDEN_PX`).
const WIDEN: f32 = 2.0;
// Node flags (ribbon.rs `node_flag`).
const F_LAST: u32 = 1u;
const F_STRAIGHT: u32 = 2u;

// Two neighbouring cross-sections (ribbon.rs `GpuNode`).
struct Node {
    @location(0) ends: vec4<f32>,
    @location(1) uv: vec4<f32>,
    @location(2) tint: vec4<f32>,
    @location(3) depth: vec2<f32>,
    @location(4) ids: vec2<u32>,
};
struct NextNode {
    @location(5) ends: vec4<f32>,
    @location(6) uv: vec4<f32>,
    @location(7) tint: vec4<f32>,
    @location(8) depth: vec2<f32>,
};

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    // What the two ends of the cross-section through this pixel read.
    @location(0) uv: vec4<f32>,
    @location(1) tint: vec4<f32>,
    // 0 at the first end, 1 at the second.
    @location(2) across: f32,
    // The quad's two long sides as lines: unit normal and offset.
    @location(3) @interpolate(flat) side_a: vec3<f32>,
    @location(4) @interpolate(flat) side_b: vec3<f32>,
    @location(5) @interpolate(flat) ids: vec2<u32>,
};

struct FsOut {
    @location(0) color: vec4<f32>,
    @location(1) emissive: vec4<f32>,
};

// The line through `p` along `dir`.
fn line(p: vec2<f32>, dir: vec2<f32>) -> vec3<f32> {
    let n = vec2<f32>(-dir.y, dir.x) / max(length(dir), 1e-6);
    return vec3<f32>(n, dot(n, p));
}

@vertex
fn vs_main(@builtin(vertex_index) vi: u32, here: Node, next: NextNode) -> VsOut {
    var out: VsOut;
    out.ids = here.ids;
    if (((here.ids.x >> 16u) & F_LAST) != 0u) {
        out.pos = vec4<f32>(0.0, 0.0, 0.0, 1.0);
        return out;
    }
    let e0 = here.ends - g.work_origin.xyxy;
    let e1 = next.ends - g.work_origin.xyxy;

    // The corner is worked out from its own cross-section alone: the quad on the other side of it
    // gets the same one.
    let far = (vi & 2u) != 0u;
    let ends = select(e0, e1, far);
    let span = ends.zw - ends.xy;
    let wide = length(span);
    let k = select(0.0, WIDEN / wide, wide > 1e-3);
    let along = select(-k, 1.0 + k, (vi & 1u) != 0u);
    // The image is linear in 1 / depth. Moved outwards that must stay above zero, so on a
    // cross-section of a few pixels the two depths are brought closer together.
    let inv = 1.0 / select(here.depth, next.depth, far);
    let near = min(inv, vec2<f32>(min(inv.x, inv.y) * (1.0 + 0.5 / max(k, 1e-6))));
    let w = 1.0 / mix(near.x, near.y, along);
    let at = ends.xy + span * along;
    let ndc = vec2<f32>(at.x / g.work_size.x * 2.0 - 1.0, 1.0 - at.y / g.work_size.y * 2.0);
    out.pos = vec4<f32>(ndc * w, 0.0, w);
    out.across = along * near.y * w;
    out.uv = select(here.uv, next.uv, far);
    out.tint = select(here.tint, next.tint, far);

    // The two long sides, both seen in the direction of the strip. Where it turns so tightly that
    // the inner one runs backwards or stands still, the outer one gives the direction. Backwards
    // is across the cross-sections, not against the outer side: seen from low down the two sides
    // of a sound piece part by more than a right angle.
    var a = e1.xy - e0.xy;
    var b = e1.zw - e0.zw;
    let s0 = e0.zw - e0.xy;
    let s1 = e1.zw - e1.xy;
    let s = s0 + s1;
    if (dot(a, a) < 1e-6) {
        a = b;
    } else if (dot(b, b) < 1e-6) {
        b = a;
    } else if (dot(s0, s1) > 0.0 && (s.x * a.y - s.y * a.x) * (s.x * b.y - s.y * b.x) < 0.0) {
        if (dot(a, a) < dot(b, b)) {
            a = -a;
        } else {
            b = -b;
        }
    }
    out.side_a = line(e0.xy, a);
    out.side_b = line(e0.zw, -b);
    return out;
}

@fragment
fn fs_main(in: VsOut) -> FsOut {
    // Read before anything branches: the sampler needs the neighbouring pixels.
    var c = textureSample(image, samp_aniso, mix(in.uv.xy, in.uv.zw, clamp(in.across, 0.0, 1.0)));

    // How much of the pixel lies between the two sides. A strip thinner than a pixel keeps its
    // share, and it does not matter which side is which, so a strip may turn over.
    let frag = in.pos.xy;
    let a = clamp(0.5 + dot(in.side_a.xy, frag) - in.side_a.z, 0.0, 1.0);
    let b = clamp(0.5 + dot(in.side_b.xy, frag) - in.side_b.z, 0.0, 1.0);
    var cov = abs(a + b - 1.0);

    let clip_idx = in.ids.x & 0xffffu;
    if (clip_idx != 0u) {
        let clip = clips[clip_idx];
        let half = max((clip.rect.zw - clip.rect.xy) * 0.5, vec2<f32>(0.0));
        let r = min(clip.params.x, min(half.x, half.y));
        let q = abs(frag + g.work_origin - (clip.rect.xy + clip.rect.zw) * 0.5) - half + r;
        let d = length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
        cov = cov * clamp(0.5 - d, 0.0, 1.0);
    }

    if (((in.ids.x >> 16u) & F_STRAIGHT) != 0u) {
        c = vec4<f32>(c.rgb * c.a, c.a);
    }
    var out: FsOut;
    out.color = c * in.tint * cov;
    out.emissive = vec4<f32>(0.0);
    // Bloom as in shape.wgsl: intensity and threshold are packed as two halves.
    if (in.ids.y != 0u) {
        let bloom = unpack2x16float(in.ids.y);
        let straight = out.color.rgb / max(out.color.a, 1e-4);
        let peak = max(straight.r, max(straight.g, straight.b));
        out.emissive = vec4<f32>(out.color.rgb * bloom.x * smoothstep(bloom.y - 0.7, bloom.y + 0.7, peak), 0.0);
    }
    return out;
}
