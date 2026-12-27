import fs from 'fs';
// AmgOneF1 wheel bar, v7 hardware board (orch-hypercar). Plate coords: x -660..660, y 126..240; shown at 2x on black.
const S = 2, X0 = -660, Y0 = 126, W = 1320, H = 114;
const px = (x) => (x - X0) * S, py = (y) => (y - Y0) * S;
const lens = (i) => [-297 + 54 * i, 208];
let d = '';
const grip = (side) => {
  // upswept grip: inner edge up from the bar, a rising crest to a tall rounded cut end, floor under the bar
  const m = (x, y) => `${px(side * x)},${py(y)}`;
  return `M ${m(392, 238)} L ${m(392, 168)} C ${m(392, 150)} ${m(410, 146)} ${m(440, 142)} C ${m(500, 134)} ${m(560, 132)} ${m(620, 128)} ` +
    `C ${m(646, 127)} ${m(660, 140)} ${m(660, 168)} L ${m(660, 206)} C ${m(660, 226)} ${m(648, 238)} ${m(630, 238)} Z`;
};
const defs = `
<defs>
 <pattern id="weave" width="8" height="8" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
  <rect width="8" height="8" fill="#0b0b0d"/><rect width="4" height="8" fill="#141416"/><rect y="0" width="8" height="4" fill="#101012" opacity=".6"/>
 </pattern>
 <linearGradient id="coat" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity=".16"/><stop offset=".12" stop-color="#fff" stop-opacity=".05"/><stop offset=".3" stop-color="#fff" stop-opacity="0"/></linearGradient>
 <linearGradient id="coatx" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#fff" stop-opacity="0"/><stop offset=".25" stop-color="#fff" stop-opacity=".06"/><stop offset=".3" stop-color="#fff" stop-opacity="0"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient>
 <radialGradient id="face" cx=".36" cy=".3" r=".8"><stop offset="0" stop-color="#34353a"/><stop offset=".5" stop-color="#191a1d"/><stop offset="1" stop-color="#0f1012"/></radialGradient>
 <linearGradient id="gripg" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#2a2a2d"/><stop offset=".25" stop-color="#1a1a1c"/><stop offset="1" stop-color="#101011"/></linearGradient>
 <filter id="soft" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="9"/></filter>
 <filter id="soft2"><feGaussianBlur stdDeviation="1.4"/></filter>
 <filter id="nap"><feTurbulence type="fractalNoise" baseFrequency=".9" numOctaves="2" seed="4"/><feColorMatrix values="0 0 0 0 .5  0 0 0 0 .5  0 0 0 0 .52  0 0 0 .55 0"/></filter>
</defs>`;
d += `<rect width="${W * S}" height="${H * S}" fill="#000"/>`;
// bar carbon band
const bx0 = px(-392), bx1 = px(392), by0 = py(172), by1 = py(238);
d += `<rect x="${bx0}" y="${by0}" width="${bx1 - bx0}" height="${by1 - by0}" rx="14" fill="url(#weave)"/>`;
d += `<rect x="${bx0}" y="${by0}" width="${bx1 - bx0}" height="${by1 - by0}" rx="14" fill="url(#coat)"/>`;
d += `<rect x="${bx0}" y="${by0}" width="${bx1 - bx0}" height="${by1 - by0}" rx="14" fill="url(#coatx)"/>`;
d += `<path d="M ${bx0 + 16} ${by0 + 3} L ${bx1 - 16} ${by0 + 3}" stroke="#fff" stroke-opacity=".30" stroke-width="2" filter="url(#soft2)"/>`; // one sharp clear-coat line along the roll
for (const side of [-1, 1]) {
  // contact shadow on the carbon and under the grip
  d += `<path d="${grip(side)}" fill="#000" opacity=".85" transform="translate(${side * 3},6)" filter="url(#soft)"/>`;
  d += `<path d="${grip(side)}" fill="url(#gripg)"/>`;
  d += `<path d="${grip(side)}" fill="#fff" filter="url(#nap)" opacity=".5"/>`;
  // rolled edge catch (one key, upper left) and the cut end's lit face
  d += `<path d="${grip(side)}" fill="none" stroke="#fff" stroke-opacity=".13" stroke-width="2.4" stroke-dasharray="${side < 0 ? '0 0' : '0 0'}"/>`;
}
for (let i = 0; i < 12; i++) {
  const [cx, cy] = lens(i), x = px(cx), y = py(cy), R = 20 * S;
  d += `<circle cx="${x}" cy="${y}" r="${R + 3.5}" fill="#000"/>`;
  d += `<circle cx="${x}" cy="${y}" r="${R}" fill="#6d6f75"/>`; // pale frosted lip
  d += `<circle cx="${x}" cy="${y}" r="${R - 5}" fill="url(#face)"/>`; // darker smoked face
  d += `<ellipse cx="${x - 9}" cy="${y - 11}" rx="6.5" ry="3.6" fill="#fff" opacity=".42" transform="rotate(-28 ${x - 9} ${y - 11})"/>`; // one key glint (upper left)
}
d += `<text x="14" y="${H * S - 12}" font-family="Titillium Web, sans-serif" font-size="15" fill="#9a9ca2">AmgOneF1 v7 hardware board: lens face darker than its pale lip with one key glint; carbon fine and dark under one sharp clear-coat line; grips upswept to a rounded cut end with a contact shadow; one key (upper left).</text>`;
fs.writeFileSync('board_v7_bar.svg', `<svg xmlns="http://www.w3.org/2000/svg" width="${W * S}" height="${H * S}" viewBox="0 0 ${W * S} ${H * S}">${defs}${d}</svg>`);
