// Glance zones for board v3, from gen_v3.mjs's geometry. Prints "look name X,Y,W,H MIN" lines.
const clamp = (v, a = 0, b = 1) => Math.max(a, Math.min(b, v));
const AR = 1486, ACX = 1920, ACY = 1550 + AR;
const U = [-1.0, -0.926, -0.828, -0.719, -0.592, -0.426, -0.228, 0, 0.281, 0.616, 1.0];
const uOf = rpm => { const k = clamp(rpm / 1000, 0, 10), i = Math.min(9, Math.floor(k)), t = k - i; return U[i] + (U[i + 1] - U[i]) * t; };
const onArc = (u, dr = 0) => { const x = ACX + 525.5 * u, ang = Math.asin((x - ACX) / AR); return [ACX + (AR + dr) * Math.sin(ang), ACY - (AR + dr) * Math.cos(ang)]; };
const DC = [1920, 1800], DR = 262, DA = [-180, -157, -133, -108, -83, -57, -29, 0, 31, 62, 92];
const aOf = rpm => { const k = clamp(rpm / 1000, 0, 10), i = Math.min(9, Math.floor(k)), t = k - i; return (DA[i] + (DA[i + 1] - DA[i]) * t) * Math.PI / 180; };
const pol = (a, r) => [DC[0] + r * Math.sin(a), DC[1] - r * Math.cos(a)];
const box = (cx, cy, w, h) => `${Math.round(cx - w / 2)},${Math.round(cy - h / 2)},${Math.round(w)},${Math.round(h)}`;
const Z = [];
// Corsa: live
Z.push(['corsa', 'gear', '1770,1640,310,260', 7], ['corsa', 'speed', '1820,1930,200,120', 4.5], ['corsa', 'power', '2240,1830,180,95', 4.5],
  ['corsa', 'g_value', '1560,1868,90,68', 4.5], ['corsa', 'gear_prev', '1650,1760,70,80', 4.5], ['corsa', 'gear_next', '2120,1760,70,80', 4.5]);
// Corsa: static print (numerals, legends, units, rotor labels)
for (const k of [0, 2, 5, 7, 9, 10]) { const big = k >= 4, [x, y] = onArc(uOf(k * 1000), big ? -74 : -58); Z.push(['corsa', `num_${k}`, box(x, y, big ? 64 : 44, big ? 64 : 44), 2.5]); }
Z.push(['corsa', 'mph', '1996,1948,84,48', 2.5], ['corsa', 'POWER_label', '2320,1782,140,52', 2.5], ['corsa', 'THR', '1200,2006,80,48', 2.5],
  ['corsa', 'tyre_label', '1250,1540,120,50', 2.5], ['corsa', 'rotor_CORSA', '1689,1973,80,36', 2.5], ['corsa', 'rotor_SPORT', '1596,1932,104,52', 2.5]);
// Strada: live
Z.push(['strada', 'gear', '1820,1662,200,184', 7], ['strada', 'speed', '1860,1862,120,80', 4.5], ['strada', 'power', '2320,1752,105,62', 4.5],
  ['strada', 'g_value', '1436,1890,64,48', 4.5]);
for (const k of [1, 3, 5, 7, 9, 10]) { const [x, y] = pol(aOf(k * 1000), DR - 72); Z.push(['strada', `num_${k}`, box(x, y, 50, 50), 2.5]); }
Z.push(['strada', 'mph', '1876,1938,88,46', 2.5], ['strada', 'RPM_label', '1872,2016,96,24', 2.5], ['strada', 'POWER_label', '2316,1714,112,48', 2.5],
  ['strada', 'rotor_STRADA', '1400,1950,120,52', 2.5]);
for (const [look, name, z, min] of Z) console.log(`${look} ${name} ${z} ${min}`);
