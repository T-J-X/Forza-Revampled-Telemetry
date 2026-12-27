// Light layer from each board's own preview page (keeps its @font-face fonts), minus the drawn glass.
import fs from 'fs';
const src = 'D:/FH6/dashes/carplay_island/boards/R7/';
const out = process.argv[2];
for (const name of ['R7_A_idle','R7_B_cruise_toast','R7_C_build_up','R7_D_shift_point','R7_E_limiter_lateral']) {
  const html = fs.readFileSync(src + name + '_preview.html', 'utf8');
  const els = html.split(/(?=<)/);
  const isGlass = e => /url\(#(rim|lip)[A-Z]\)/.test(e) || /stroke-opacity="0\.09"/.test(e);
  const n = els.filter(isGlass).length;
  fs.writeFileSync(`${out}/${name}_light.html`, els.filter(e => !isGlass(e)).join(''));
  console.log(name, 'removed', n);
}
