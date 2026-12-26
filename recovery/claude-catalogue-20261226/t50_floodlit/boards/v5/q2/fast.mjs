// node fast.mjs <state,...> [compact]: renders only the lit region of a board frame, then lays it on a black 3840 x 2160 frame.
// The SVG's own units do not change: against a full render 0.3 % of the values differ, by at most 13 of 255.
import fs from 'node:fs'; import { spawnSync } from 'node:child_process'; import { decode, encode } from './png.mjs';
const VR = process.env.HOME + '/Documents/Dash_Tools/bin/visual-review.exe', compact = process.argv[3] === 'compact';
const [X, Y, W, H] = compact ? [1320, 810, 1200, 540] : [1152, 1467, 1536, 656], pre = compact ? 'c_' : '';
for (const s of process.argv[2].split(',')) {
  const t0 = Date.now(), svg = fs.readFileSync(`${pre}${s}.svg`, 'utf8'), head = 'width="3840" height="2160" viewBox="0 0 3840 2160"';
  if (!svg.includes(head)) throw new Error('header'); const tmp = `_${pre}${s}`;
  fs.writeFileSync(tmp + '.svg', svg.replace(head, `width="${W}" height="${H}" viewBox="${X} ${Y} ${W} ${H}"`));
  const r = spawnSync(VR, ['render-svg', process.cwd() + '/' + tmp + '.svg', '--size', W + 'x' + H, '--out', process.cwd() + '/' + tmp + '.png'], { encoding: 'utf8' });
  if (r.status !== 0) throw new Error(r.stderr || r.stdout);
  const c = decode(tmp + '.png'); if (c.w !== W || c.h !== H) throw new Error(`size ${c.w}x${c.h}`);
  const full = { w: 3840, h: 2160, d: new Uint8Array(3840 * 2160 * 4) }; for (let i = 3; i < full.d.length; i += 4) full.d[i] = 255;
  for (let y = 0; y < H; y++) full.d.set(c.d.subarray(y * W * 4, (y + 1) * W * 4), ((Y + y) * 3840 + X) * 4);
  encode(`${pre}full_${s}.png`, full); encode(`${pre}crop_${s}.png`, c); fs.unlinkSync(tmp + '.svg'); fs.unlinkSync(tmp + '.png');
  console.log(`${pre}${s} ${((Date.now() - t0) / 1000).toFixed(0)} s`);
}
