import fs from 'node:fs';
const ed = (f, list) => { let s = fs.readFileSync(f, 'utf8'); for (const [a, b] of list) { if (s.split(a).length !== 2) throw new Error(f + ': ' + a.slice(0, 60)); s = s.replace(a, () => b); } fs.writeFileSync(f, s); };
let l = fs.readFileSync('lib.mjs', 'utf8'); const i = l.indexOf('  studio: ['), j = l.indexOf('\n', i); if (i < 0) throw 1;
l = l.slice(0, i) + `  studio: [['key', 0, 38, 2.2, .35, .35, 1.2, [1, .97, .92]], ['ring0', 5, 32, 1.7, 1.2, .30, .55, [1, .98, .94], 1], ['ring1', 78, 32, 1.7, 1.0, .20, .22, [1, .97, .92], 1], ['ring2', 150, 31, 1.7, .9, .14, .08, [.88, .94, 1], 1], ['ring3', 215, 31, 1.7, .9, .14, .09, [.84, .92, 1], 1], ['ring4', 285, 32, 1.7, 1.0, .18, .18, [.94, .97, 1], 1], ['sky', [-.30, -.40], 1.3, .9, .7, .12, [1, .99, .97]], ['low', [.1, .30], 1.5, .7, .3, .02, [1, .97, .93]]],` + l.slice(j);
l = l.replace("// the dash's studio: a window at the key, a cooler one across from it, a dim strip over the top, an overhead sheet whose edge crosses the sapphire, a low sheet over the movement", "// the dash's studio: a ring of five strips, warm and bright at the key, cool and dim across from it, so every polished chamfer finds one; the flats see only a dim sheet off to one side");
fs.writeFileSync('lib.mjs', l);
ed('geo2.mjs', [
  ["export const PLY = {", "/** Which view's ply maps the carbon reads (they cover the view's width). */\nexport const plyFor = v => Object.assign(PLY, { view: v.tag, tile: v.env[2], x0: v.env[0], y0: v.env[1] });\nexport const PLY = {"],
  // the bar runs on under the envelope's edge, which cuts it: no lower chamfer, so no straight bright line
  ["bar: [224.5, 239.6, 392]", "bar: [224.5, 254, 392]"],
  ["Math.min(f, MECH.bottom - y);\n}\nexport function bar()", "f;\n}\nexport function bar()"],
  ["zoned([-hx - 1, y0 - 24, hx + 1, 240], 0.45", "zoned([-hx - 1, y0 - 24, hx + 1, 255], 0.45"],
]);
ed('all.mjs', [["const v = G.V[opt.view || 'cockpit'], at = [0, v.piv]", "const v = G.V[opt.view || 'cockpit']; G.plyFor(v); const at = [0, v.piv]"], ["[-54.2, -46.2, -38.2, -30.2, -22.1, -14.1, -6.1]", "[-54.2, -46.2, -38.2, -30.2, -22.1, -14.1, -6.1]"]]);
