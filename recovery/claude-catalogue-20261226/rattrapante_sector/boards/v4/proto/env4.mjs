// Nothing lit outside the envelopes, every state of both views, to the pixel. node env4.mjs <board dir>
import { readPNG } from './png.mjs';
const B = process.argv[2], S = ['01_idle', '02_mid_cruise', '03_build_up', '04_shift', '05_limiter', '05b_limiter_off', '06_drift_braking'], ENV = { cockpit: [1200, 1515, 1440, 560], hood: [1040, 1540, 1760, 400] };
for (const v of Object.keys(ENV)) { const [ex, ey, ew, eh] = ENV[v]; let out = 0, x0 = 1e9, y0 = 1e9, x1 = -1, y1 = -1;
  for (const s of S) { const { W, H, px } = readPNG(`${B}/full_${v}_${s}.png`);
    for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) { const i = (y * W + x) * 4; if (px[i] > 0 || px[i + 1] > 0 || px[i + 2] > 0) { if (x < ex || y < ey || x >= ex + ew || y >= ey + eh) out++; if (x < x0) x0 = x; if (x > x1) x1 = x; if (y < y0) y0 = y; if (y > y1) y1 = y; } } }
  console.log(`${v}: ${out} px not off outside its envelope ${ex},${ey} ${ew}x${eh} in seven states; the light ends ${x0 - ex} px from its left edge, ${y0 - ey} from the top, ${ex + ew - 1 - x1} from the right, ${ey + eh - 1 - y1} from the bottom`); }
