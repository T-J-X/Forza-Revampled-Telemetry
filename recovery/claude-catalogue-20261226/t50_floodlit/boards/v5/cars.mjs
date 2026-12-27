// cars.mjs <state>: the compact layout on the Subaru (0.674x) and the GT-R (0.438x), both at 1:1
import { decode, encode, region, scale, lay } from './png.mjs';
const s = process.argv[2], box = region(decode(`c_full_${s}.png`), 1320, 810, 1200, 540);
const sub = decode('D:/FH6/osd/plate-study/renders_game/plate-study/subaru_legacy/stock_plate.png');
// the factory dials are always covered (TJX): the housing's place, painted out here because it is orch-scrim's part
const poly = [[92, 384], [120, 338], [190, 300], [300, 272], [480, 262], [640, 269], [752, 295], [832, 336], [872, 386], [900, 580], [66, 580]].map(p => p.map(v => v * 2));
const inside = (x, y) => { let c = false; for (let i = 0, j = poly.length - 1; i < poly.length; j = i++) { const [xi, yi] = poly[i], [xj, yj] = poly[j]; if ((yi > y) !== (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi) c = !c; } return c; };
for (let y = 520; y < 1160; y++) for (let x = 120; x < 1810; x++) { let k = 0; for (const [a, b] of [[-6, -6], [6, -6], [-6, 6], [6, 6], [0, 0]]) if (inside(x + a, y + b)) k += 0.2; if (k > 0) { const i = (y * 1920 + x) * 4; for (let c = 0; c < 3; c++) sub.d[i + c] = Math.round(sub.d[i + c] * (1 - 0.94 * k)); } }
lay(sub, scale(box, 809 / 1200), 558, 588, 54);
encode(`c_sub_${s}.png`, region(sub, 330, 330, 1270, 760));
const g = decode('D:/FH6/orchestrators/scrim/compact/gtr_box_1to1.png');
lay(g, scale(box, 526 / 1200), 537, 362, 35);
encode(`c_gtr_${s}.png`, region(g, 440, 230, 720, 440)); console.log(s);
