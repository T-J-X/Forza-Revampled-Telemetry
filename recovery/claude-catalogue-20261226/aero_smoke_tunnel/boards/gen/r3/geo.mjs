// Board r3 geometry, local 4K px round the cockpit anchor (1920, 1835), x right, y down.
// Shared by the Blender scene and the board composer, so the plate and the live layer line up.
import { spline, smin, smax, clamp, ss } from './car.mjs';
export { spline, smin, smax, clamp, ss };
export const AX = 1920, AY = 1835, ENV = [-720, -320, 1440, 560];
export const RIM = 14, LIP = 9, RING = 12;
export const sdRR = (x, y, cx, cy, hw, hh, r) => { const qx = Math.abs(x - cx) - hw + r, qy = Math.abs(y - cy) - hh + r; return Math.hypot(Math.max(qx, 0), Math.max(qy, 0)) + Math.min(Math.max(qx, qy), 0) - r; };
export const dOuter = (x, y) => -sdRR(x, y, 0, -35, 720, 274, 60);                 // frame outline: y -309..239 = 1526..2074
export const dCav = (x, y) => -sdRR(x, y, 0, -35, 720 - RIM, 274 - RIM, 60 - RIM);   // black recess inside the rim
// The window is a wind tunnel in plan: contraction at the rake, test section, diffuser.
export const WT = -199, WB = 214;
export const halfWin = spline([[-240, 446], [-199, 440], [-150, 431], [-90, 420], [0, 416], [90, 417], [160, 423], [214, 431], [300, 440]]);
const slope = (y) => Math.sqrt(1 + ((halfWin(y + 1) - halfWin(y - 1)) / 2) ** 2);
export const dPocket = (x, y, pad = 0, k = 40, bottom = true) => { // > 0 inside the window's milled pocket, grown by pad
  const side = (halfWin(clamp(y, -215, 230)) + pad - Math.abs(x)) / slope(clamp(y, -215, 230));
  let d = smin(side, y - (WT - pad), k); if (bottom) d = smin(d, WB + pad - y, k); return d;
};
export const dHole = (x, y) => dPocket(x, y) - LIP;
export const dMetal = (x, y) => Math.min(dOuter(x, y), smax(-dCav(x, y), dPocket(x, y, RING, 26, false), 22), -dPocket(x, y));
// The rev tube: the rake's smoke manifold. Along the header, round the corner, down beside the gear.
export const TUBE = { y: -232, x0: -664, r: 34, lx: 474, y1: -6, R: 11, bore: 7.8 };
const Lh = TUBE.lx - TUBE.r - TUBE.x0, La = Math.PI * TUBE.r / 2, Lv = TUBE.y1 - (TUBE.y + TUBE.r);
export const TLEN = Lh + La + Lv;
export function tubeAt(s) { // s px along the centre line -> [x, y, tx, ty]
  if (s <= Lh) return [TUBE.x0 + s, TUBE.y, 1, 0];
  if (s <= Lh + La) { const t = (s - Lh) / TUBE.r; return [TUBE.lx - TUBE.r + TUBE.r * Math.sin(t), TUBE.y + TUBE.r * (1 - Math.cos(t)), Math.cos(t), Math.sin(t)]; }
  return [TUBE.lx, TUBE.y + TUBE.r + s - Lh - La, 0, 1];
}
export const NOZ = Array.from({ length: 11 }, (_, k) => (k - 5) * 62), TIP = -164;
export const CAR = [0, 0], CS = 0.95, TABLE = 140;                                       // car 228 px long, nose up
export const GEAR = { x: 596, base: 20, cap: 206 }, SPEED = { x: 596, base: 168, cap: 112 }, LEFT = -567;
export const PLUG = { x: 474, y0: -2, y1: 22 };
