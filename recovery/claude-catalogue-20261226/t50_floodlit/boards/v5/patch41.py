# patch41.py: board v5 with Lead . Design's stage 4 changes (12-22 16:47): the wall lit almost evenly with a crisp line on its lip and a
# second, weaker one behind a dark gap; the red step 8 px deep and parallel to the rail; the vanes in the hood's shade; the leather's hue 210.
# Same numbers as the code: grade.rs (recipe), plates.rs, dial.rs.
s = open('gen5.mjs', encoding='utf-8').read().replace('\r\n', '\n')
def sub(a, b, n=1):
    global s
    assert s.count(a) == n, (s.count(a), a[:90]); s = s.replace(a, b)
# 1 the wall: each lamp reaches 200 px along it, the foot has 0.45 of the lip, weak light is deeper in colour
sub("const add = (...cs)", """const lin = c => '#' + c.map(v => Math.round(255 * enc(v)).toString(16).padStart(2, '0')).join('');
const deepG = b => 0.43 + 0.57 * Math.max(0, Math.min(1, (b - 0.12) / 0.63));   // the light's green by its strength, as in the recipe
const add = (...cs)""")
sub("  return { lim, sh, t, turned,", """  const expo = 1 / (1 + 0.5 * (glow - 0.62)), rim = 1 + 0.12 * Math.max(0, Math.min(1, (glow - 1.02) / 0.23)), near = off => { const w = 2 * 222 * Math.sin(rad(off) / 2); return (200 / Math.hypot(200, w)) ** 3; };
  const wallSum = a => { let c = [0, 0, 0]; LAMPS.forEach((l, i) => { c = add(c, mul(wcol[i], l.w * near(a - l.a))); }); return mul(c, glow * expo * rim * 0.57 * (lim ? 1 : 1)); };
  const wallEven = (a, up) => { const rise = 1 - 0.55 * (1 - up) ** 2.2, c = mul(wallSum(a), rise); return lin([c[0], c[1] * 0.65 / 0.42 * deepG(rise * 0.45), c[2]]); };
  const wallLine = (a, share) => { const c = wallSum(a), m = Math.max(...c), p = c.map(v => v + (m - v) * 0.2); return lin([p[0] * share, p[1] * share * 0.65 / 0.42, p[2] * share]); };
  return { wallEven, wallLine, lim, sh, t, turned,""")
a = s.index("  s += conic(FACE, 213.2, 240, a => L.wallAt(a, 0.20, 0.70))"); b = s.index("  // ---- face\n")
s = s[:a] + """  for (let i = 0; i < 12; i++) { const h = 23.2 / 12, r = 206.4 + i * h; s += conic(r, r + h + (i < 11 ? 1.2 : 0), 240, a => L.wallEven(a, (i + 0.5) / 12)); }
  s += `<circle r="${FACE + 0.2}" fill="none" stroke="#000" stroke-width="1.6" stroke-opacity="0.75"/>`;
  s += conic(229.7, 231.7, 240, a => L.wallLine(a, 1.6)) + conic(234.1, 235.5, 240, a => L.wallLine(a, 0.8));
""" + s[b:]
# 2 the red step: one red, 8 px deep, both outer corners cut by 3 px
a = s.index("    const a0 = A(st.shift / 1000), a1 = A(st.lim / 1000), r0 = 206.4"); b = s.index("    const [x0, y0] = P(188, a1), [x1, y1] = P(RAIL_O, a1);")
s = s[:a] + """    const a0 = A(st.shift / 1000), a1 = A(st.lim / 1000), r0 = 206.4, r1 = K.compact ? 216.5 : 214.4, ch = Math.min(3 / r1 * 180 / Math.PI, 0.4 * (a1 - a0)), low = r1 - ch * Math.PI / 180 * r1;
    const out = [P(low, a0)]; for (let i = 0; i <= 24; i++) out.push(P(r1, a0 + ch + (a1 - a0 - 2 * ch) * i / 24)); out.push(P(low, a1)); for (let i = 24; i >= 0; i--) out.push(P(r0, a0 + (a1 - a0) * i / 24));
    s += `<path d="M${out.map(q => q.map(f).join(' ')).join('L')}Z" fill="${L.lim ? '#FF6350' : '#DC4235'}"/>`;
""" + s[b:]
# 3 no printed rung under a raised block
sub("    if (!half && !dense) continue;\n", "    if ((!half && !dense) || k % 10 === 0) continue;\n")
# 4 the vanes: dark at the top, brightest two thirds of the way down, ending 6 px above the bar; the hood shades the outer one most
sub("""<rect x="${x}" y="-156" width="3.4" height="96" fill="#39424B"/><rect x="${x}" y="-156" width="1.3" height="96" fill="#949FAB" fill-opacity="${0.85 - 0.12 * i}"/>""",
    """<rect x="${x}" y="-156" width="3.4" height="86" fill="url(#vane)" fill-opacity="${0.55 - 0.08 * i}"/><rect x="${x}" y="-156" width="1.5" height="86" fill="url(#vane)" fill-opacity="${1 - 0.12 * i}"/>""")
sub("""<linearGradient id="frm\"""", """<linearGradient id="vane" x1="0" y1="-154" x2="0" y2="-70" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#14181C"/><stop offset="0.3" stop-color="#4A5159"/><stop offset="0.67" stop-color="#8C949D"/><stop offset="1" stop-color="#6C747C"/></linearGradient><linearGradient id="frm\"""")
# 5 the leather's hue: 210
for a, b in [('#1E2737', '#1E2A37'), ('#151C28', '#151E28'), ('#0C1119', '#0C1219'), ('stop-color="#070A0F"', 'stop-color="#070B0F"'), ('fill="#2B3850"', 'fill="#2A3C4F"')]: assert a in s; s = s.replace(a, b)
open('gen5.mjs', 'w', encoding='utf-8', newline='\n').write(s); print('ok')
