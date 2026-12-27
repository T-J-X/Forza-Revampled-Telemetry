import { readPNG } from '../png.mjs';
for (const [f, x0, y0, w, h] of [['full_cockpit_01_idle.png', 1740, 1700, 360, 320], ['full_cockpit_02_mid_cruise.png', 1740, 1700, 360, 320], ['full_hood_01_idle.png', 1780, 1660, 280, 240], ['full_hood_02_mid_cruise.png', 1780, 1660, 280, 240], ['full_hood_06_drift_braking.png', 1780, 1660, 280, 240]]) {
  const im = readPNG(f); let a = 1e9, b = -1, c = 1e9, d = -1;
  for (let y = y0; y < y0 + h; y++) for (let x = x0; x < x0 + w; x++) { const i = (y * 3840 + x) * 4; if (im.px[i] > 0.9 && im.px[i + 1] > 0.9 && im.px[i + 2] > 0.85) { a = Math.min(a, x); b = Math.max(b, x); c = Math.min(c, y); d = Math.max(d, y); } }
  console.log(f, 'glyph box', a, c, b - a + 1, 'x', d - c + 1, 'centre x', ((a + b + 1) / 2).toFixed(1), 'vs 1920; centre y', ((c + d + 1) / 2).toFixed(1));
}
