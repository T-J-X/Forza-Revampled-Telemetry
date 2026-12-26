# SkylineR34Mfd: plate recipe for board v4 (board v4.1, R0 PASS 2026-12-16 09:10)

Runs only after R0 PASS. Recipe file: `tools/asset-forge/src/recipes/skyline_r34_mfd.rs` on branch `claude/project-thread-tenxez`. Order per AGENTS.md rule 14: ComfyUI textures first, then Blender, on the local 3070 through `gpu-lock` (the cloud lane closed 2026-12-08). Every sprite at 1 px per 4K px (rendered at 2 px and box-filtered), at the key light's rest azimuth and its +-25 deg swing (3 keys), so the cluster cross-fades them with lateral G.

## ComfyUI (SDXL + 4x-UltraSharp, 4096 px, seamless, neutralised to luminance before Blender)
| Texture | Use | Status |
|---|---|---|
| `skyline_r34_mfd_dial_print_v3` | grain of the printed tach and speedometer faces | passed 1:1 on the sprites 2026-11-29 (the master came back orange from the "orange peel" wording; luminance only reaches Blender); to be re-vetted by Tools · Asset check (A4, A11) |
| `skyline_r34_mfd_pod_plastic_v3` | moulded charcoal of the MFD housing | passed on the 20 px pod rim; the housing is now a 470x352 face, so re-vet at that scale (soft seam bands seen at 0.17x) |
| (no new texture) | the binnacle panel's satin brushing | procedural `mat::brushed` in Blender (one-direction, roughness 0.36), not SDXL: a third SDXL texture bought nothing a procedural anisotropic brush does not do at 1 px per 4K px; checked at 1:1 with the plates |

## Blender (hero library parts)
| Sprite | Geometry (local px) | Materials | Was |
|---|---|---|---|
| `binnacle` | panel x -238..700, y -302..222: arch R 264 round the tach (20,-40), R 224 round the speedometer (478,-40), lower body from y +20 with R 40 corners; dial wells R 249 and R 209, 8 px deep | satin aluminium (procedural `mat::brushed`, roughness 0.36, held to p95 <= 0.16 under the cabin rig), machined key-side edge | new |
| `tach_face` | R 226 | dial print, tinted by the cluster | kept (re-render with the gear window cut-out narrowed) |
| `tach_bezel` | ring R 240, chrome inner chamfer about 0.28 of the band (sign-off F26); gear window frame 164 wide at the top, 140 at the bottom, 46..204 below the hub | black plastic, polished chrome chamfer, matte wall | changed (window, chamfer) |
| `hub` | R 26 | satin black chrome | kept |
| `needle` | tach blade tail 44, tip 204 | painted acrylic, tinted | kept |
| `speedo_face` | R 186 with the odometer window cut-out 136x60 at 109 below the hub | dial print | new (replaces `mini_face`) |
| `speedo_bezel` | ring R 200, the same chamfer rule; odometer window frame | as the tach bezel | new (replaces `mini_bezel`, `speed_frame`) |
| `speedo_needle` | tail 36, tip 168 | painted acrylic | new |
| `mfd_housing` | 470x352, R 26, hood lip 12 px; screen step 354x216 down 10 px; joystick ring R 34 with knurl; four buttons 72x20 | pod plastic v3, satin chrome knurled joystick ring, black REV. LED seat at (185,-114) | new (replaces `pod_tile`, `pod_g`) |
| `rev_led` | lens R 11 in a bezel R 16 | smoked red lens (deeper tint than v1's `lamp_cap`, sign-off F31), unlit: the cluster draws the steady halo and the white-hot on-phase core (board v4.1) | new (replaces `lamp_cap`) |

Dropped: `pod_tile`, `pod_g`, `speed_frame`, `mini_face`, `mini_bezel`, `lamp_cap` (board v4 has no floating tiles, digital box, mini dial or lamp row).

Fixes carried from the sign-off board: F30 (seam across the moulded frames at y = 0: fix the object-space mapping in `plastic_mat` / `frame_mesh` before rendering the MFD housing), F44 (ledger master names written as `hero_skyline_r34_mfd_<stem>/<file>`), F43 (use the prebuilt `lcd_backlight_mura` in the LCDs, or log it unused).

Then: P3 (ComfyUI contact sheet + 1:1 crop) and P4 (Blender hero + 1:1 crop) posts, a row in `D:\FH6\orchestrators\asset-check\INBOX.md` with the exact paths, and no dash code until Asset check and Lead · Design's 1:1 look pass (PIPELINE stage 4).
