import fs from 'node:fs';
let t = fs.readFileSync('gen5.mjs', 'utf8');
const rep = (a, b, all) => { if (!t.includes(a)) throw new Error('missing: ' + a.slice(0, 90)); t = all ? t.split(a).join(b) : t.replace(a, () => b); };
rep('#DCE2E8', '#77818B', false);                       // the shared logo zone draws the brand in ink_label (alpha 120 of 255)
rep("seg(186, 207, A(st.shift / 1000) - 1.6, A(st.lim / 1000) + 2)", "seg(184, 208, A(st.shift / 1000) - 2.4, A(st.lim / 1000) + 2.8)");
// ---- materials board: what each part is made of, where it sits and which step makes it
rep("const base = { shift: 8439,", `function materials(st) {
  const L = light(st), F = { font: 'Jost', a: 'start' };
  const M = [
    ['Suede, black', 'Hood underside above the vents, where the lamps sit', 'Base 0.012 linear, roughness 0.95, soft sheen. Nap 3 to 5 px, brushed both ways', 'ComfyUI: seamless 4096 px master, then Blender', c => \`<rect width="400" height="250" fill="#14181F"/><rect width="400" height="250" fill="#fff" filter="url(#nap)" opacity="0.30"/><rect width="400" height="250" fill="#fff" filter="url(#suede)" opacity="0.24"/><rect width="400" height="250" fill="url(#mk)"/>\`],
    ['Leather, navy', 'Both brows, one stitched seam to the suede', 'Base 0.020 / 0.027 / 0.045, roughness 0.50. Grain 5 to 7 px, thread 0.35', 'ComfyUI if approved, else the hero library, then Blender', c => \`<rect width="400" height="250" fill="#2B3850"/><rect width="400" height="250" fill="#fff" filter="url(#grainD)" opacity="0.5"/><rect width="400" height="250" fill="#fff" filter="url(#grainL)" opacity="0.18"/><rect width="400" height="250" fill="url(#mk)"/><path d="M0 178 H400" stroke="#000" stroke-width="3"/><path d="M0 172 H400" stroke="#8FA3C2" stroke-width="2" stroke-dasharray="8 5"/>\`],
    ['Aluminium, bead blasted', 'Knob carriers left and right', 'Real metal 0.91, roughness 0.45, exposure -3, knee 0.12 to 0.35', 'Blender', c => \`<rect width="400" height="250" fill="url(#alu)"/><rect width="400" height="250" fill="#fff" filter="url(#blast)" opacity="0.14"/><rect width="400" height="250" fill="url(#mk)"/>\`],
    ['Black titanium, machined', 'Pod lip and its fine teeth, polished edge', 'Base 0.085, roughness 0.36, edge 0.24 at roughness 0.15', 'Blender', c => \`<rect width="400" height="250" fill="#1B2026"/>\${Array.from({ length: 62 }, (_, i) => \`<rect y="\${i * 4}" width="400" height="1" fill="#fff" fill-opacity="\${f(0.015 + 0.04 * ((i * 7919) % 11) / 11)}"/>\`).join('')}<rect width="400" height="250" fill="url(#mk)"/><rect width="400" height="7" fill="#7C8792"/>\`],
    ['Turned metal, blue-black', 'Dial face: circular grain, six hidden lamps', 'Base 0.10 / 0.12 / 0.16, roughness 0.24, 64 grooves, lamps tinted live', 'Blender: white lamp plates, colour added at run time', c => \`<g transform="translate(30,20) scale(1.55)">\${pod(st, L, 9)}</g>\`],
    ['White lacquer and red tip', 'Needle; printed numerals and rail in the same white', 'Needle live. Printing at one constant 0.62, never rising with the revs', 'Blender needle, kit text', c => \`<rect width="400" height="250" fill="#0B0E12"/><path d="M40 131 L350 126 L350 130 L40 141 Z" fill="#A9B6C3"/><path d="M40 121 L350 124 L350 127 L40 131 Z" fill="#F4F7FA"/><path d="M350 124 L378 125 L378 129 L350 130 Z" fill="#FF3A2E"/>\`],
  ];
  let s = defs(L) + '<defs><linearGradient id="mk" x1="0" y1="0" x2="0.35" y2="1"><stop offset="0" stop-color="#C9D8EE" stop-opacity="0.20"/><stop offset="0.45" stop-color="#C9D8EE" stop-opacity="0.03"/><stop offset="1" stop-color="#000" stop-opacity="0.55"/></linearGradient><clipPath id="mclip"><rect width="400" height="250" rx="10"/></clipPath></defs>';
  s += '<rect width="3840" height="2160" fill="#07090C"/>';
  s += T('T50Floodlit board v5: materials', 160, 190, 74, { ...F, w: 600, c: '#F1F4F7' }) + T('Swatches are drawn; the real ones come from ComfyUI and Blender and go to Asset check before any code.', 160, 250, 36, { ...F, w: 400, c: '#9AA5AF' });
  M.forEach((m, i) => { const x = 160 + (i % 2) * 1780, y = 340 + Math.floor(i / 2) * 330;
    s += \`<g transform="translate(\${x},\${y})"><g clip-path="url(#mclip)">\${m[4]()}</g><rect width="400" height="250" rx="10" fill="none" stroke="#2A323A" stroke-width="2"/>\` + T(String(i + 1), 34, 52, 40, { font: 'Jost', w: 700, c: '#F1F4F7', a: 'middle' }) + T(m[0], 440, 52, 46, { ...F, w: 600, c: '#F1F4F7' }) + T(m[1], 440, 106, 32, { ...F, w: 500, c: '#C2CBD3' }) + T(m[2], 440, 160, 29, { ...F, w: 400, c: '#9AA5AF' }) + T(m[3], 440, 210, 29, { ...F, w: 500, c: '#7FB2E6' }) + '</g>'; });
  return s;
}
const base = { shift: 8439,`);
rep("const only = ", "fs.writeFileSync(`${OUT}/materials.svg`, svg(materials({ ...base, id: 'm', rpm: 3000, mph: 0, gear: 'N', t: [0, 0, 0, 0], hp: 0, peak: 0 })));\nconst only = ");
fs.writeFileSync('gen5.mjs', t);
