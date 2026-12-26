// ArNavWayfinder board round 3.1 (limiter = 10 Hz beads, gear sill at the shift; rails carry the shift, REV-LIMITER-SPEC 7), cockpit: envelope 1440x560 = 4K (1200,1515)-(2640,2075), anchor local (720,320).
import { makeBoard, C } from "./arnav_lib_r31.mjs";
const out = process.argv[2], fontDir = process.argv[3];
const write = makeBoard({ prefix: "R31", fontDir, W: 1440, H: 560, AX: 720, AY: 320, VPY: -100, f: 2176 / 1.1, h: 1.1, ZN: 2176 / 260, kl: false,
  chevX: [100, 180, 260, 340, 420], chevY: -258, chevWH: [13, 21], statusX: 680, statusY: -258, sill: 50, hzHalf: 560,
  rail: { a: [551, 160], b: [190.6, -10] },
  gear: { size: 214, y: -112 }, speed: { x: -200, y: -112, size: 160, lab: 38 }, labSize: 28,
  ghost: { x: 70, y: -128, size: 84 }, right: { x: 230, dy: -150, dsize: 100, dlab: 30, gy: -66, gsize: 50, glabw: 84 },
  postNext: 13, postFar: 9, postOpen: 8, floorNext: [64, 64], floorFar: [50, 40],
  noteX: 40, noteY: 172,
  notes: ["SOURCE: gates and road are remembered from this car's own earlier passes (position x/z, brake onset). Position bytes 244..255: position source unverified (check C). Uncharted: curve from a_lat / v^2 only (verified).",
    "GATE KEY: open dashed = seen once; solid body = two passes agree within 4 m; amber = next gate. Near plane (gear, readouts) and road/gates are two depths: the near gate covers the far one, the gear covers the gate.",
    "HERO PART FOR BLENDER: the next-gate frame (two machined sapphire posts and lintel, lit left edge). Idle level of the rpm rails: under 0.20 luminance (#2F6FD6), brightening with revs.", "LIMITER: rails steady; only the two 40 px beads strobe, 10 Hz, white-hot (C2 on, C3 off); reduced_flash = 2 Hz breath at 40% depth. SHIFT: steady violet sill under the gear."] });
const k = 0.001;
write({
  A_cruise_charted: { gear: "5", speed: 112, rpm: 0.55, chev: 0, charted: true, k, tint: C.accent, gates: [[95, true, true], [125, true, false]], gateDist: 95, delta: "−0.42", ghost: "", down: 0, g: 0 },
  B_brake_gate: { gear: "5", speed: 131, rpm: 0.48, chev: 0, charted: true, k: 0.0026, tint: C.caution, gates: [[48, true, true], [70, false, false]], gateDist: 48, delta: "+0.18", ghost: "3", down: 2, g: 0 },
  B2_build_up: { gear: "4", speed: 119, rpm: 0.84, chev: 5, charted: true, k: 0.0007, tint: C.accent, gates: [[110, true, true]], gateDist: 110, delta: "−0.61", ghost: "", down: 0, g: 0 },
  C_shift_point: { gear: "4", speed: 128, rpm: 0.92, chev: 5, shiftNow: true, charted: true, k: 0.0007, tint: C.accent, gates: [[110, true, true]], gateDist: 110, delta: "−0.61", ghost: "", down: 0, g: 0 },
  C2_limiter: { gear: "4", speed: 131, rpm: 1, chev: 5, shiftNow: true, charted: true, k: 0.0007, tint: C.accent, gates: [[110, true, true]], gateDist: 110, delta: "−0.61", ghost: "", down: 0, g: 0 },
  C3_limiter_off: { gear: "4", speed: 131, rpm: 1, chev: 5, shiftNow: true, limOff: true, charted: true, k: 0.0007, tint: C.accent, gates: [[110, true, true]], gateDist: 110, delta: "−0.61", ghost: "", down: 0, g: 0 },
  D_uncharted: { gear: "3", speed: 74, rpm: 0.7, chev: 2, charted: false, k: -0.0024, tint: C.secondary, gates: [], gateDist: 0, delta: "−0.05", ghost: "", down: 0, g: 0 },
  E_depth_g0: { gear: "4", speed: 96, rpm: 0.6, chev: 1, charted: true, k: 0, tint: C.accent, gates: [[110, true, true], [150, true, false]], gateDist: 110, delta: "−0.20", ghost: "", down: 0, g: 0 },
  F_depth_g1: { gear: "4", speed: 96, rpm: 0.6, chev: 1, charted: true, k: 0, tint: C.accent, gates: [[110, true, true], [150, true, false]], gateDist: 110, delta: "−0.20", ghost: "", down: 0, g: 1.0, par: 4 },
}, out);
