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
  grand-feu enamel depth, forged carbon — and environment plates.
- **No:** metals, guilloché, carbon twill, anything that must be exact, symmetric or relit.
  Those are procedural in Blender (`blender-hero-assets`). SDXL never draws a whole cluster: it
  invents numerals and breaks geometry.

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

## Seamless tiling (`texture::make_texture`)

1. txt2img 1024² (refiner if present).
2. `half_offset` in Rust (no core ComfyUI roll node) → seams move to the centre cross.
3. Masked img2img (denoise 0.55) with `seam_mask(w, h, 0.08)` repaints only the cross.
4. 4x upscale (4096²), resize to the target, `img::make_seamless` band 0.04 as a final guard,
   `img::tile_seam_score` printed — reject anything above the existing comfy set's QA line.
   (That number is a seam measurement in pixel values, not a review score.)
5. All assets are 4K: keep the 4096² image as the master and write it to the dash's folder in
   `D:\FH6\dashes\<snake_name>\masters\` on the FH6 drive (the Google Drive folder `FH6 WheelDash v2 - 4K Masters` when the disk is absent). Git gets
   the compressed runtime file.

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
| `carbon_forged` | forged carbon, marbled chopped flakes under resin | woven, twill | 61631 |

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
- ComfyUI jobs run on the rented 24 GB pod by default (TJX, 2026-11-27: cloud first):
  `--lane cloud` before the asset-forge command runs the same graphs there, under
  one of the ten cloud lock files, queued with `gpu-lock run --lane cloud` (root `SKILLS.md`, section 5;
  `docs/cloud-gpu.md`).
  Measured there on 2026-11-27: the same 4096² texture in 9 to 12 s once the checkpoint is
  loaded, against 27 s here. The 8 GB rules in this section apply when a job runs on this PC.
- Measured on this card (2026-11-27): 1024² at 32 steps plus the 4x upscale to 4096² takes 58 s
  and peaks at 7.5 GB.
- `Comfy::run_retry` frees VRAM (`POST /free`) and retries once on an out-of-memory error;
  `texture.rs` calls `free()` after each job so Blender gets the card back.
- Tiled VAE always; keep generation near 1 MP and upscale with the 4x model, never generate at
  2048².
- If ComfyUI must be started, `Comfy::connect` launches the portable build; it is shared with
  other chats, so never kill it.
