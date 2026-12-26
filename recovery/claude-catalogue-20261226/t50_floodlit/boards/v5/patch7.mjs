import fs from 'node:fs';
let t = fs.readFileSync('gen5.mjs', 'utf8');
const rep = (a, b, all) => { if (!t.includes(a)) throw new Error('missing: ' + a.slice(0, 90)); t = all ? t.split(a).join(b) : t.replace(a, () => b); };
rep("  s += `<path d=\"${seg(190, RAIL_O - 0.4, A(st.shift / 1000), A(st.lim / 1000))}\"", "  s += `<path d=\"${seg(186, 207, A(st.shift / 1000) - 1.6, A(st.lim / 1000) + 2)}\" fill=\"#030303\"/>`;\n  s += `<path d=\"${seg(K.compact ? 184 : 189, RAIL_O, A(st.shift / 1000), A(st.lim / 1000))}\"");
// one pod, two layouts: K holds what the compact layout changes
rep("function defs(L) {", "let K = { cap: CAP, gear: 160, gy: 56, compact: false };\nfunction defs(L) {");
const p0 = t.indexOf('function pod(st, L, top) {'), p1 = t.indexOf('const porsche =');
let pod = t.slice(p0, p1).split('CAP + 1').join('K.cap + 1').split('CAP - 4').join('K.cap - 4').split('CAP - 6.6').join('K.cap - 6.6').split('CAP - 6,').join('K.cap - 6,').split('CAP - 7').join('K.cap - 7').split('CAP - 8').join('K.cap - 8').split('${CAP + 3}').join('${K.cap + 3}').split('${CAP + 5}').join('${K.cap + 5}').split('arc(CAP + 5').join('arc(K.cap + 5').split(', CAP, 200').join(', K.cap, 200');
if (/[^_.]CAP[^a-zA-Z]/.test(pod.replace(/NUM_CAP/g, ''))) console.log('left over CAP:', pod.match(/.{30}[^_.]CAP.{20}/g));
const q = (a, b) => { if (!pod.includes(a)) throw new Error('pod missing: ' + a.slice(0, 80)); pod = pod.replace(a, () => b); };
q("s += T(st.gear, 0, 56, 160, { font: 'Saira Condensed', w: 800, c: '#000', op: 0.6 })", "s += T(st.gear, 0, K.gy, K.gear, { font: 'Saira Condensed', w: 800, c: '#000', op: 0.6 })");
q("+ T(st.gear, 0, 56, 160,", "+ T(st.gear, 0, K.gy, K.gear,");
q("const cap = top > 10 ? 18.5 : NUM_CAP, nr = top > 10 ? 171 : NUM_R;\n  for (let q = 0; q <= top; q++) {", "const cap = K.compact ? 42 : top > 10 ? 18.5 : NUM_CAP, nr = K.compact ? 158 : top > 10 ? 171 : NUM_R;\n  for (let q = 0; q <= top; q += K.compact && top > 10 ? 2 : 1) {");
q("sw: top > 10 ? 1.4 : 1.9 }); }", "sw: K.compact ? 3 : top > 10 ? 1.4 : 1.9 }); }");
q('stroke="${ink}" stroke-width="1.3" stroke-opacity="0.85"/>', 'stroke="${ink}" stroke-width="${K.compact ? 2.8 : 1.3}" stroke-opacity="0.85"/>');
q('stroke="${ink}" stroke-width="1.1" stroke-opacity="0.75"/>`;', 'stroke="${ink}" stroke-width="${K.compact ? 0 : 1.1}" stroke-opacity="0.75"/>`;');
q("dense = q <= 2.0001 || q >= top - 2.0001,", "dense = !K.compact && (q <= 2.0001 || q >= top - 2.0001),");
q('stroke-width="${half ? 1.5 : 1}"', 'stroke-width="${K.compact ? 3 : half ? 1.5 : 1}"');
// lens and labels only on the full layout
const l0 = pod.indexOf('  // tyre-cold lens'), l1 = pod.indexOf('  // ---- needle:');
pod = pod.slice(0, l0) + '  if (!K.compact) {\n' + pod.slice(l0, l1) + '  }\n' + pod.slice(l1);
q("quad(K.cap - 8, NEEDLE, 5.0, 2.5)", "quad(K.cap - 8, NEEDLE, 5.0 * nw, 2.5 * nw)");
q("half(K.cap - 8, NEEDLE - 9, 4.4, 2.1, bright)", "half(K.cap - 8, NEEDLE - 9, 4.4 * nw, 2.1 * nw, bright)");
q("half(K.cap - 8, NEEDLE - 9, 4.4, 2.1, -bright)", "half(K.cap - 8, NEEDLE - 9, 4.4 * nw, 2.1 * nw, -bright)");
q("quad(NEEDLE - 9, NEEDLE, 2.1, 1.7)", "quad(NEEDLE - 9, NEEDLE, 2.1 * nw, 1.7 * nw)");
q("const na = A(Math.min(st.rpm / 1000, top + 0.12)),", "const nw = K.compact ? 1.7 : 1, na = A(Math.min(st.rpm / 1000, top + 0.12)),");
// the lamp window grows to the largest box the strobe rule allows
q("  s += `<path d=\"${seg(239.5, 253.5, -4.9, 4.9)}\" fill=\"#020303\"/>", "  const hw = K.compact ? 4.9 : 4.0;\n  s += `<path d=\"${seg(239.5, 253.5, -hw - 0.9, hw + 0.9)}\" fill=\"#020303\"/>");
q("<path d=\"${seg(239.5, 253.5, -4.9, 4.9)}\" fill=\"none\"", "<path d=\"${seg(239.5, 253.5, -hw - 0.9, hw + 0.9)}\" fill=\"none\"");
q("seg(242, 251, -4.0, 4.0)", "seg(242, 251, -hw, hw)"); q("seg(243.5, 249.5, -3.0, 3.0)", "seg(243.5, 249.5, -hw + 1, hw - 1)");
t = t.slice(0, p0) + pod + t.slice(p1);
rep('<clipPath id="capC"><circle r="${CAP - 6}"/></clipPath>', '<clipPath id="capC"><circle r="${K.cap - 6}"/></clipPath>');
// ---- compact layout: 1200 x 540, laid out again (gear cap 168, speed 96, the rest at least 42)
rep("const base = { shift: 8460,", `function compact(st, guide) {
  K = { cap: 112, gear: 240, gy: 84, compact: true };
  const L = light(st), J6 = { font: 'Jost', w: 600 };
  let s = defs(L) + '<g transform="translate(1920,1080)">';
  s += '<rect x="-600" y="-270" width="1200" height="540" rx="80" fill="#000"/>';
  s += pod(st, L, st.top).replace(/^.*?filter="url\\(#b9\\)"\\/>/, '');           // no shadow outside the box
  const sp = String(Math.round(st.mph)), hp = String(st.hp);
  s += T(sp, -432, 40, 137, { ...J6, c: '#F4F6F8' }) + T('MPH', -432, 112, 60, { ...J6, c: '#C3CBD2', ls: 4 });
  s += T(hp, 432, 40, hp.length > 3 ? 100 : 110, { ...J6, c: '#F4F6F8' }) + T('HP', 432, 112, 60, { ...J6, c: '#C3CBD2', ls: 4 });
  s += \`<image href="\${porsche}" x="292" y="-190" width="280" height="60" preserveAspectRatio="xMidYMid meet"/>\`;
  if (guide) s += '<rect x="-600" y="-270" width="1200" height="540" rx="80" fill="none" stroke="#2C9EC0" stroke-width="2"/><rect x="292" y="-190" width="280" height="60" fill="none" stroke="#2C9EC0" stroke-width="1.5" stroke-dasharray="5 4"/>';
  K = { cap: CAP, gear: 160, gy: 56, compact: false };
  return s + '</g>';
}
const base = { shift: 8460,`);
rep("fs.writeFileSync(`${OUT}/${st.id}_guide.svg`, svg(full(st, true))); }", "fs.writeFileSync(`${OUT}/${st.id}_guide.svg`, svg(full(st, true))); fs.writeFileSync(`${OUT}/c_${st.id}.svg`, svg(compact(st, false))); }");
fs.writeFileSync('gen5.mjs', t);
