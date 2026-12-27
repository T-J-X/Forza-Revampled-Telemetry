// ArNavWayfinder board round 3.1 (limiter = 10 Hz beads, gear sill at the shift; rails carry the shift, REV-LIMITER-SPEC 7), hood: envelope 1760x400 = 4K (1040,1540)-(2800,1940), anchor local (880,220).
import { makeBoard, C } from "./arnav_lib_r31.mjs";
const out = process.argv[2], fontDir = process.argv[3];
const write = makeBoard({ prefix: "R31H", fontDir, W: 1760, H: 400, AX: 880, AY: 220, VPY: -60, f: 2660 / 1.1, h: 1.1, ZN: 2660 / 160, kl: true,
  chevX: [110, 180, 250, 320, 390], chevY: -160, chevWH: [10, 16], statusX: 840, statusY: -165, sill: 40, hzHalf: 700,
  rail: { a: [586, 100], b: [293, 20] },
  gear: { size: 160, y: -62 }, speed: { x: -170, y: -62, size: 100, lab: 30 }, labSize: 24,
  ghost: { x: 62, y: -70, size: 66 }, right: { x: 200, dy: -92, dsize: 76, dlab: 24, gy: -28, gsize: 40, glabw: 70 },
  postNext: 11, postFar: 8, postOpen: 7, floorNext: [56, 52], floorFar: [44, 36],
  noteX: 40, noteY: 122,
  notes: ["SOURCE: gates and road remembered from this car's own earlier passes (position x/z, brake onset). Position bytes 244..255: position source unverified (check C).",
    "KEYLINE RULE: hood view only; the 1 px-class black keyline sits under glyphs and edges, invisible on a black scene, and holds contrast on a bright bonnet (board D).",
    "HERO PART FOR BLENDER: the next-gate frame (sapphire posts and lintel, lit left edge). Gate key: dashed = seen once, solid = two passes within 4 m, amber = next.", "LIMITER: rails steady, two 40 px beads strobe 10 Hz (C2 on, C3 off); reduced_flash 2 Hz breath. SHIFT: steady violet sill under the gear."] });
write({
  A_cruise_charted: { gear: "5", speed: 112, rpm: 0.55, chev: 0, charted: true, k: 0.001, tint: C.accent, gates: [[95, true, true], [125, true, false]], gateDist: 95, delta: "−0.42", ghost: "", down: 0, g: 0 },
  B_brake_gate: { gear: "5", speed: 131, rpm: 0.48, chev: 0, charted: true, k: 0.0016, tint: C.caution, gates: [[48, true, true], [70, false, false]], gateDist: 48, delta: "+0.18", ghost: "3", down: 2, g: 0 },
  B2_build_up: { gear: "4", speed: 119, rpm: 0.84, chev: 5, charted: true, k: 0.0007, tint: C.accent, gates: [[110, true, true]], gateDist: 110, delta: "−0.61", ghost: "", down: 0, g: 0 },
  C_shift_point: { gear: "4", speed: 128, rpm: 0.92, chev: 5, shiftNow: true, charted: true, k: 0.0007, tint: C.accent, gates: [[110, true, true]], gateDist: 110, delta: "−0.61", ghost: "", down: 0, g: 0 },
  C2_limiter: { gear: "4", speed: 131, rpm: 1, chev: 5, shiftNow: true, charted: true, k: 0.0007, tint: C.accent, gates: [[110, true, true]], gateDist: 110, delta: "−0.61", ghost: "", down: 0, g: 0 },
  C3_limiter_off: { gear: "4", speed: 131, rpm: 1, chev: 5, shiftNow: true, limOff: true, charted: true, k: 0.0007, tint: C.accent, gates: [[110, true, true]], gateDist: 110, delta: "−0.61", ghost: "", down: 0, g: 0 },
  D_over_bright_scene: { gear: "5", speed: 112, rpm: 0.55, chev: 0, charted: true, k: 0.001, tint: C.accent, gates: [[95, true, true], [125, true, false]], gateDist: 95, delta: "−0.42", ghost: "", down: 0, g: 0, backdrop: true },
  E_depth_g0: { gear: "4", speed: 96, rpm: 0.6, chev: 1, charted: true, k: 0, tint: C.accent, gates: [[110, true, true], [150, true, false]], gateDist: 110, delta: "−0.20", ghost: "", down: 0, g: 0 },
  F_depth_g1: { gear: "4", speed: 96, rpm: 0.6, chev: 1, charted: true, k: 0, tint: C.accent, gates: [[110, true, true], [150, true, false]], gateDist: 110, delta: "−0.20", ghost: "", down: 0, g: 1.0, par: 4 },
}, out);
