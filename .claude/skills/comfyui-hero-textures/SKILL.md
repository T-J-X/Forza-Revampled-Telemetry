---
name: comfyui-hero-textures
description: ComfyUI (SDXL) texture work for FH6 WheelDash hero assets through asset-forge - SDXL base + refiner, seamless tiling, 4x upscale to 4096 px masters, ControlNet depth/canny, the per-material prompt/negative cookbook, seeds and the ledger, 8 GB VRAM safety and the GPU lock. It is the step before Blender in the dash order (R&D, Penpot, ComfyUI, Blender). Use whenever a cluster needs an organic texture (leather, alcantara, enamel, forged carbon), an environment plate, or any ComfyUI job.
---

# ComfyUI hero textures

Code: `tools/asset-forge/src/hero/sdxl.rs` (graph builder) and `hero/texture.rs` (cookbook,
seamless textures, detail pass); HTTP in `src/comfy.rs`. Run everything through `asset-forge`
with the **Bash** tool, never PowerShell.

## Where it sits (TJX, 2026-11-27)

The order for every dash is R&D on the web → Penpot → **ComfyUI** → final 3D in Blender. ComfyUI
makes the textures and environment plates first; Blender's materials use them and Blender renders
the final image. ComfyUI never runs over a finished Blender render in that order, so the detail
pass below ("Render → ControlNet → refine") is not a default step: use it only when TJX asks for
it on a dash.

## What SDXL is for (and what it is not)

- **Yes:** organic surfaces Blender can't fake convincingly — leather grain, alcantara nap,
  grand-feu enamel depth — and environment plates.
- **No:** metals, guilloché, carbon twill, anything that must be exact, symmetric or relit.
  Those are procedural in Blender (`blender-hero-assets`). SDXL never draws a whole cluster: it
  invents numerals and breaks geometry.
- **No:** forged carbon. Asked for chopped flakes it draws brush strokes or stones; compute the
  chips (below, "A regular or flaked surface").
- **No:** fine relief, such as crinkled film, foil or brushed micro-texture. It draws large folds
  with baked shadows. Use noise or Voronoi ridges in Rust, or a displacement bake in Blender.

Environment plates, three lessons:

- A dark studio can't be prompted; three tries gave a grey lit room each time. The key strips are
  Blender geometry (`liquid_glass::STUDIO` panels), and the SDXL plate stands behind them on the
  cyclorama, softened, at a radiance of 0.08 to 0.30.
- A cabin behind glass needs the negatives "tan, brown, cognac leather, beige, badge, emblem,
  steering wheel, spokes". Soften it and keep about 12% of its chroma, or the glass reflects a tan
  interior.
- A plate that goes round the scene comes from `texture::make_panorama`, never from a mask of your own.

## Models

Installed: `sd_xl_base_1.0.safetensors`, `4x-UltraSharp.pth`, `sd_xl_refiner_1.0.safetensors`,
`controlnet-depth-sdxl-1.0-small.fp16.safetensors` and `controlnet-canny-sdxl-1.0-small.fp16.safetensors`
(the last three from the official stabilityai and diffusers Hugging Face orgs; `asset-forge doctor`
lists what is present). Any further download needs TJX's explicit OK.
`texture::Models::probe` switches features on when the files appear in
`models/checkpoints` / `models/controlnet`; nothing breaks when they're missing.

## Graphs (`sdxl::Job` → `sdxl::build`)

One builder covers every combination, so graphs are always valid:

- **txt2img:** `Job::new(prompt, negative, seed)` — dpmpp_2m karras, 30 steps, CFG 6, 1024².
- **Refiner hand-off:** `job.refiner = Some((name, 0.8))` — base `KSamplerAdvanced` stops at 80 %
  with leftover noise, refiner (`CLIPTextEncodeSDXLRefiner`, ascore 6 / 2.5) finishes.
- **img2img:** `job.init = Some((uploaded, denoise))` → `start_at_step = steps × (1 − denoise)`.
- **Inpaint / seam repaint:** `job.mask = Some(uploaded_mask)` → `SetLatentNoiseMask` (white =
  repaint).
- **ControlNet:** `job.control = Some(Control { model, image, canny, strength, end })` —
  depth from Blender's `depth.png` (near = white), or `canny: true` to edge-detect a beauty in
  graph. Strength 0.55–0.7, end 0.8–0.9.
- **Upscale:** `job.upscale = Some("4x-UltraSharp.pth")`.
- **Tiled VAE:** `job.tiled = true` (default) — `VAEEncodeTiled` / `VAEDecodeTiled` 512/64.

## Render → ControlNet → refine (only when TJX asks for it)

1. Blender renders the part with `Passes::ALL` (`beauty_0.png`, `depth.png`, `normal.png`).
2. `texture::detail_pass(paths, beauty, Some(depth), prompt, 0.25, seed, out)` (CLI:
   `asset-forge hero-detail <beauty.png> <out.png> --depth <depth.png>`): flattens the
   beauty on OLED black, works near 1 MP, img2img at denoise 0.2–0.35, ControlNet depth when
   installed (else plain img2img), refiner when installed, scales back, **restores the beauty's
   alpha** so the result drops into the same `ImagePaint` rect.
3. Compare against the plain beauty at 100 % zoom: keep the pass only if it adds real micro-detail
   without moving an edge. Above 0.35 denoise SDXL starts redrawing geometry — don't.

## Seamless textures (`hero/texture.rs`, tested by `hero/tile.rs`)

| Call | For |
|---|---|
| `make_texture` | a tile that repeats both ways |
| `restyle_texture` | the same, with a picture of yours as the source |
| `make_panorama` | a 2:1 plate that wraps left to right |
| `make_patch` | a surface no larger than the picture; it has no seam step |

1. txt2img near 1 MP, with the refiner. The picture is kept as `<name>_base.png`.
2. Rolled by half, so its old borders cross in the middle. Their two sides are evened out in tone and
   repainted (denoise 0.55, band 0.08), and SDXL's own pixels go back outside the band.
3. 4x upscale with the far side as padding, then resized.
4. The build stops if the borders do not meet or are a copy of the centre, if a stamp repeats inside
   the tile, if a line is left through the middle, or if the texture is no longer the picture SDXL
   drew. `asset-forge tile-vet <png>` runs all but the last test on any tile.
5. Look at it yourself at 1:1: the whole, the middle, the corner of a 2x2 sheet, and the texture beside
   its `_base` picture. Asset check does the same (A12).

Every tile and panorama with a seam step from 2026-11-27 until PR 194 (`main` c8eb8d7b, 2026-12-22) is
damaged, also one that has passed. The list: `D:\FH6\orchestrators\tools\seam-noise-2026-12-22\LIST.md`.
Delete its `.fp` file and build it again. Never call `img::make_seamless` on a finished tile: it copies
the centre over the borders.

All assets are 4K: keep the 4096² image as the master and write it to the dash's folder in
`D:\FH6\dashes\<snake_name>\masters\` on the FH6 drive (the Google Drive folder `FH6 WheelDash v2 - 4K Masters` when the disk is absent). Git gets
the compressed runtime file.

### A regular or flaked surface

SDXL can't invent a structure that repeats (weave, knit, ribs, perforation, flakes). Compute it on the
CPU, with every repeat dividing the tile's size, and use SDXL at most to add life to it:

- **The detail pass:** img2img over overlapping 1024² pieces that wrap round the tile, with cosine
  feathers, denoise 0.16 to 0.32, canny 0.3 to 0.75.
- **After it, look at 1:1 and 4x for the structure the source had** (the ends of the floats, the steps
  of the stitches). If the pass smoothed it away, deepen it in the source and lower the denoise.
  Blotches go by dividing by a wide blur of the luminance, in linear light.
- **A regular weave can pass every number and still jump in phase.** Look at the corner where four tiles
  meet, at 1:1.
- **Forged carbon** is computed whole, by `hero/carbon.rs`: `asset-forge texture carbon_forged <dir>
  4096 <seed>`, in seconds and without the card. Take a seed of your own. In a recipe:
  `carbon::file(dir, 4096, SEED)`, then `mat::forged(&layout, tile_px).set("direction", direction)` with
  `dark` 0.003 and `light` 0.32, the scrim plate's numbers. A middling flake comes out `tile_px` / 58
  long. The `_gloss` and `_frosted` pictures have the light baked in: for boards, not for Blender.
  Compare a finished plate with the photo by the share of area brighter than half of the picture's own
  99th percentile (15% on the real part), never by multiples of the median.

Use the tile in Blender with `mat::leather(..).set("texture", path).set("tile_px", 520.0)`.

## Prompt cookbook (`texture::COOKBOOK`)

Shared negative `texture::NEGATIVE`: text, watermark, logo, frame, perspective, lighting falloff,
objects, seams, blur, cartoon. Per material:

| Name | Prompt core | Extra negative | Seed |
|---|---|---|---|
| `leather_black_pebble` | black full-grain nappa, fine pebble grain, flat top-down, even diffuse, tileable | stitching, perforation, plastic | 61207 |
| `leather_cognac` | cognac aniline, natural grain, tan variation | stitching, plastic | 61311 |
| `alcantara_black` | black alcantara microfibre, soft nap, directional sheen | leather pores | 61419 |
| `enamel_grand_feu` | deep blue grand-feu enamel, glassy depth, suspended bubbles | numerals, hands | 61523 |

Prompt rules: always "macro photograph … flat top-down … even diffuse light … seamless tileable
texture"; lighting comes from Blender, so the texture must be flat-lit. Never put a brand or
text in a prompt.

## Seeds and the ledger

- Every job is cached with a `.fp` fingerprint of its graph next to the output: same prompt,
  seed and models → no GPU work.
- Record seed, prompt name, models and licence (SDXL output: CreativeML Open RAIL++-M, as the
  existing comfy rows do) via `Spec::licence` in `ctx.image`, so
  `assets/ASSETS.md` stays reproducible. In a dash recipe, write the dash's own
  `assets/clusters/<snake_name>/ASSETS.md` instead (recipe, seed, licence and the master's file
  name), as `recipes/bosch_ddu.rs` does, and never commit the shared ledger files that
  `asset-forge build` rewrites.

## 8 GB VRAM safety

- One GPU job at a time on this card, across Blender and ComfyUI and across every thread. Hold
  `%USERPROFILE%\Documents\Dash_Tools\gpu.lock` for the job through `gpu-lock` (root `SKILLS.md`, section 5). Never
  start ComfyUI work while a Cycles render is running from the same recipe.
- Every ComfyUI job runs on this PC's card, one at a time, through `gpu-lock run` on the local lane
  (root `SKILLS.md`, section 5). The rented cloud lane closed on 2026-12-08 (root `AGENTS.md`
  rule 15), so never put `--lane cloud` before an asset-forge command.
  Measured on 2026-11-27: a 4096² texture takes 27 s here once the checkpoint is loaded. The 8 GB
  rules in this section apply to every job.
- Measured on this card (2026-11-27): 1024² at 32 steps plus the 4x upscale to 4096² takes 58 s
  and peaks at 7.5 GB.
- `Comfy` refuses a run that `gpu-lock` started on `light` or `build`, and so does Blender: one job of
  theirs fills the card. Under load the server can stop answering for a minute or two while its job
  runs on, so reads are tried three times. In a script of your own do the same, and never repeat a
  submit.
- `Comfy::run_retry` frees VRAM (`POST /free`) and retries once on an out-of-memory error;
  `texture.rs` calls `free()` after each job so Blender gets the card back.
- Tiled VAE always; keep generation near 1 MP and upscale with the 4x model, never generate at
  2048².
- If ComfyUI must be started, `Comfy::connect` launches the portable build; it is shared with
  other chats, so never kill it.
