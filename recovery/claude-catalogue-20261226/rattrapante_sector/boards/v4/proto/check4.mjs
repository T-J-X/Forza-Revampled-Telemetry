// Self-review of a board folder: glance on every frame, static over 13 pictures, flash, colour vision, stretch, fit. node check4.mjs <board dir>
import { execFileSync } from 'node:child_process'; import fs from 'node:fs';
import { G, numR, angle, base } from './board4.mjs';
const VR = `${process.env.USERPROFILE}/Documents/Dash_Tools/bin/visual-review.exe`, B = process.argv[2].replace(/\\/g, '/'), C = `${B}/check`; fs.mkdirSync(C, { recursive: true });
const S = ['01_idle', '02_mid_cruise', '03_build_up', '04_shift', '05_limiter', '05b_limiter_off', '06_drift_braking'], X = ['x1', 'x2', 'x3', 'x4', 'x5', 'x6'];
const run = a => { try { return execFileSync(VR, a, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] }); } catch (e) { return (e.stdout || '') + (e.stderr || '') + `\nexit ${e.status}\n`; } };
/** The box round the numeral 5, where the board puts it. */
const five = v => { const q = angle({ ...base, fan: v.fan }, 5000), r = numR(v, '5', q), a = q * Math.PI / 180; return `${Math.round(v.ax + r * Math.sin(a)) - 27},${Math.round(v.ay + v.piv - r * Math.cos(a)) - 30},54,60:2.5`; };
const Z = {
  cockpit: { gear: '1810,1745,220,220', speed: '2217,1855,230,110', scale5: five(G.cockpit), unit: '2290,1970,84,40:2.5', shift: '1745,1618,180,36:3', red: '2000,1632,130,36:3', flash: '1880,1649,80,26:4.5' },
  hood: { gear: '1830,1700,180,180', speed: '2196,1766,180,92', scale5: five(G.hood), unit: '2244,1862,84,40:2.5', shift: '1820,1580,100,32:3', red: '1996,1592,128,34:3', flash: '1880,1608,80,26:4.5' },
};
const all = ['gear', 'speed', 'scale5', 'unit'], want = { '01_idle': all, '02_mid_cruise': all, '03_build_up': [...all, 'shift'], '04_shift': [...all, 'shift'], '05_limiter': [...all, 'red', 'flash'], '05b_limiter_off': [...all, 'red'], '06_drift_braking': all };
const ax = v => ['--anchor', v];
for (const v of ['cockpit', 'hood']) {
  if (!fs.existsSync(`${B}/full_${v}_01_idle.png`)) continue; let g = '';
  for (const s of S) g += `== ${v} ${s}\n` + run(['glance', `${B}/full_${v}_${s}.png`, ...want[s].flatMap(z => ['--zone', `${z}:${Z[v][z]}`]), '--out', `${C}/glance_${v}_${s}`]);
  fs.writeFileSync(`${C}/glance_${v}.txt`, g); console.log(g.split('\n').filter(l => /^==|^zone/.test(l)).map(l => l.replace(/ at .*?: bright/, ': bright')).join('\n'));
  const pics = [...S.map(s => `${B}/full_${v}_${s}.png`), ...X.map(s => `${B}/full_${v}_${s}.png`)].filter(p => fs.existsSync(p)), t = run(['static', ...pics, '--view', v, '--mask', Z[v].gear, '--mask', Z[v].speed, '--out', `${C}/static_${v}.png`]);
  fs.writeFileSync(`${C}/static_${v}.txt`, t); console.log(`== static ${v}, ${pics.length} pictures\n` + t);
  const D = `${C}/flash_seq_${v}`; fs.mkdirSync(D, { recursive: true }); for (let i = 0; i < 20; i++) fs.copyFileSync(`${B}/full_${v}_${i % 2 ? '05b_limiter_off' : '05_limiter'}.png`, `${D}/frame_${String(i).padStart(2, '0')}.png`);
  const fl = run(['flash', D, '--frames', '0-19', '--fps', '20', '--out', `${C}/flash_${v}.png`]); fs.writeFileSync(`${C}/flash_${v}.txt`, fl); console.log(`== flash ${v}\n` + fl); fs.rmSync(D, { recursive: true });
  const st = run(['stretch', `${B}/full_${v}_05_limiter.png`, '--anchor', v, '--out', `${C}/stretch_${v}.png`]); fs.writeFileSync(`${C}/stretch_${v}.txt`, st); console.log(`== stretch ${v}\n` + st);
}
for (const s of ['03_build_up', '04_shift', '05_limiter']) run(['cvd', `${B}/full_cockpit_${s}.png`, '--view', 'cockpit', '--out', `${C}/cvd_${s}`]);
