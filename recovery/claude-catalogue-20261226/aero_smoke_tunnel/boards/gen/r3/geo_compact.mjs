// The compact binnacle layout: orch-scrim's frozen box, 1200 x 540, origin at its centre, corners r 80
// (D:\FH6\orchestrators\scrim\compact\COMPACT-BOX.md). Laid out again, not the big dash shrunk: no metal frame, no scale
// numerals, no yaw, no logo; the smoke manifold, seven thicker threads round the clay car, the gear and the speed.
import { spline, smin, smax, clamp, ss } from './car.mjs';
export { spline, smin, smax, clamp, ss };
export const NAME = 'compact', AX = 600, AY = 270, ENV = [-600, -270, 1200, 540], FRAME = false;
export const sdRR = (x, y, cx, cy, hw, hh, r) => { const qx = Math.abs(x - cx) - hw + r, qy = Math.abs(y - cy) - hh + r; return Math.hypot(Math.max(qx, 0), Math.max(qy, 0)) + Math.min(Math.max(qx, qy), 0) - r; };
export const dBox = (x, y) => -sdRR(x, y, 0, 0, 600, 270, 80);
export const WT = -176, WB = 258;
export const dHole = (x, y) => Math.min(dBox(x, y) - 10, 158 - x);          // the smoke ends inside the box and short of the tube's leg
export const TUBE = { y: -220, x0: -520, r: 44, lx: 200, y1: 10, R: 17, bore: 12.4 };
const Lh = TUBE.lx - TUBE.r - TUBE.x0, La = Math.PI * TUBE.r / 2, Lv = TUBE.y1 - (TUBE.y + TUBE.r);
export const TLEN = Lh + La + Lv;
export function tubeAt(s) { if (s <= Lh) return [TUBE.x0 + s, TUBE.y, 1, 0]; if (s <= Lh + La) { const t = (s - Lh) / TUBE.r; return [TUBE.lx - TUBE.r + TUBE.r * Math.sin(t), TUBE.y + TUBE.r * (1 - Math.cos(t)), Math.cos(t), Math.sin(t)]; } return [TUBE.lx, TUBE.y + TUBE.r + s - Lh - La, 0, 1]; }
export const NOZ = Array.from({ length: 7 }, (_, k) => -190 + (k - 3) * 98), TIP = -138, NS = 1.5;
export const CAR = [-190, 52], CS = 1.3, TABLE = 0;                          // car 312 px long: 137 px on the GT-R
export const GEAR = { x: 398, base: 36, cap: 246 }, SPEED = { x: 398, base: 212, cap: 128 }, LEFT = null;
export const PLUG = { x: 200, y0: 16, y1: 40 };
export const THREAD = { peak: 0.35, w0: 1.6, w1: 1.45 };                     // threads 5.5 px at the tip (2.4 px on the GT-R)
export const SMOKE = { x0: -600, y0: -180, w: 780, h: 450 }, UNIONS = [150, TLEN - 120], PS = 1.28;
