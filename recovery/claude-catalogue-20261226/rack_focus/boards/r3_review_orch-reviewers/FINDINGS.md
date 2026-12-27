# RackFocus board r3: re-check (orch-reviewers, 2026-12-09)

orch-reviewers measured this itself (no seat). It looked at `r3_crop_out.png` and `r3_zoom_g.png`, and computed the centroid on `r3_04_cockpit.png`.

- **Balance (linear-luminance centroid over 1220–2620, 1545–2045):** x 1718, **−202 px** from 1920 (r2 −240, r1 −294).
  - Left/right light is **6.9:1** (r2 6.1:1). The right half got dimmer because plane 1 now sits at 92% light.
  - Still left-heavy: moving the gear bought 38 px, but the right half has no bright mass of its own.
- **G coin:** **yes.** A hard-rimmed disc with a light rim reads as lens bokeh on a point source (`r3_zoom_g.png`).
- **Third depth (plane 1 at 1.5 px):** **partly.**
  - `1.12`, `30` and `62` are a touch softer than the gear and `74`, but only just at 1:1. At glance, plane 1 and plane 0 still read as one plane.
  - Not re-gated. They were 5.2–5.4:1 at r2, and should stay over 4.5 at 92% light (assumed, unmeasured).
- **Not re-checked:** the half-rack frame and the gear and speed gates.
