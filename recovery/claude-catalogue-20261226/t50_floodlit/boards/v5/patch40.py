# patch40.py: board v5 as Lead . Design answered it on 12-22 13:07: gen5q.mjs with the redline as the unbroken ladder, each streak
# at its own strength, the open 4 set by its own outline, and the car's rim (photo 08: 160 notches, key block, one light line).
s = open('gen5q.mjs', encoding='utf-8').read().replace('\r\n', '\n')
def sub(a, b, n=1):
    global s
    assert s.count(a) == n, (s.count(a), a[:90]); s = s.replace(a, b)
# 1 streaks: strength of the lamp's own ray and of the one opposite, and how much brighter each gets towards the rim (photo 01, streaks.py)
sub("const LAMPS = [{ a: 326, w: 0.85, o: 0 }, { a: 62, w: 1, o: 0.12 }, { a: 96, w: 0.5, o: 0.34 }, { a: 178, w: 0.55, o: 0.72 }, { a: 208, w: 0.4, o: 0.6 }, { a: 292, w: 0.45, o: 0.28 }];",
    "const LAMPS = [{ a: 326, w: 0.85, o: 0, ray: [0.61, 0.48], rim: [1.2, 1] }, { a: 62, w: 1, o: 0.12, ray: [0.42, 0.10], rim: [2, 1.4] }, { a: 96, w: 0.5, o: 0.34, ray: [0.76, 0.14], rim: [1.5, 1.6] }, { a: 178, w: 0.55, o: 0.72, ray: [0.30, 0.40], rim: [1, 1] }, { a: 208, w: 0.4, o: 0.6, ray: [0.21, 0.06], rim: [1, 1] }, { a: 292, w: 0.45, o: 0.28, ray: [0.26, 1], rim: [1.2, 1] }];")
sub("const env = opp ? 0.50 * (0.55 + 0.45 * (1 - u)) : (0.35 + 0.65 * Math.exp(-(((u - 0.80) / 0.26) ** 2)));\n      const w = l.w * env * L.glow,",
    "const env = l.ray[+opp] * (1 + (l.rim[+opp] - 1) * smooth((u - 0.55) / 0.4));\n      const w = env * L.glow,")
# 2 redline: red cells under the unbroken rail, the car's low step on the wall behind them, no black ground
a, b = s.index("  // red zone: the rail's own squares"), s.index("  // numerals: upright, wide and square")
s = s[:a] + '''  // red zone, on the wall behind the cells: the car's low step with chamfered ends, from the live shift point to the live limiter
  {
    const a0 = A(st.shift / 1000), a1 = A(st.lim / 1000), r0 = 206.4, r1 = K.compact ? 216.5 : 215.2, ch = Math.min(1.9, 0.4 * (a1 - a0));
    const face = L.lim ? '#FF6350' : '#DC4235', side = L.lim ? '#D8402E' : '#A5281E';
    const tri = (a, b) => `<path d="M${[P(r0, a), P(r1, b), P(r0, b)].map(q => q.map(f).join(' ')).join('L')}Z" fill="${side}"/>`;
    s += `<path d="${seg(r0, r1, a0 + ch - 0.05, a1 - ch + 0.05)}" fill="${face}"/>${tri(a0, a0 + ch)}${tri(a1, a1 - ch)}`;
    const [x0, y0] = P(188, a1), [x1, y1] = P(RAIL_O, a1); s += `<path d="M${f(x0)} ${f(y0)} L${f(x1)} ${f(y1)}" stroke="#C6D0DA" stroke-width="${K.compact ? 3 : 2.4}"/>`;   // the limiter: the car's longer rung
  }
''' + s[b:]
sub("  s += `<path d=\"${arc(RAIL_O, START, end)}\" fill=\"none\"",
    "  s += `<path d=\"${seg(K.compact ? 192 : RAIL_I, RAIL_O, A(st.shift / 1000), A(st.lim / 1000))}\" fill=\"${L.lim ? '#FF6350' : '#DC4235'}\"/>`;   // the rail's own cells, red; rails and rungs run on over them\n  s += `<path d=\"${arc(RAIL_O, START, end)}\" fill=\"none\"")
sub("dense = !K.compact && (q <= 2.0001 || q >= top - 2.0001)", "dense = !K.compact && (q <= 2.0001 || q >= Math.min(top - 2, Math.floor(st.shift / 1000)) - 0.0001)")
sub("    if (A(q) > A(st.shift / 1000) - 4.6 && A(q) < A(st.lim / 1000) + 4.6) continue;\n", "")
# 3 the open 4 touches the ink circle with its own outline
sub("    let lo = 90, hi = 190;", """    if (q % 10 === 4) { const w = 0.875 * size, h = 0.75 * size, x0 = ink.w / 2 - w; ink.p = ink.p.filter(p => p[0] < x0 - 1e-3); for (const [u, v] of [[0, 0], [.205, 0], [.61, .19], [1, .49], [1, .735], [.61, 1], [.38, 1], [0, .735]]) ink.p.push([x0 + u * w, (v - 0.5) * h]); }
    let lo = 90, hi = 190;""")
# 4 the rim after photo 08: black inner wall, one light line, a dark step, then the light band with 160 notches and the smooth key block at twelve
a = s.index("  for (let k = 0; k < 400; k++)"); b = s.index("  s += `<circle r=\"${LIP0}\" fill=\"none\" stroke=\"#000\" stroke-width=\"2.4\"/>`;")
s = s[:a] + '''  const satin = [[0, '#0A0C0E'], [0.35, '#20262C'], [0.7, '#48515B'], [1, '#97A2AE']];
  const top_ = a => 0.05 + 0.95 * bell(a, -30, 42) + 0.72 * bell(a, 34, 34) + 0.12 * bell(a, 180, 60);
  s += conic(257.6, 264.4, 240, a => ramp(satin, Math.min(1, top_(a))));
  for (let k = 4; k <= 156; k++) { const a = k * 2.25; s += `<path d="${seg(259.6, 262.8, a - 0.32, a + 0.32)}" fill="#050607"/>`; }
  s += `<path d="${seg(257.6, 264.6, -7.4, 7.4)}" fill="#07080A"/><path d="M-28 ${f(-Math.sqrt(265.8 ** 2 - 784))} L-28 -256.6 L28 -256.6 L28 ${f(-Math.sqrt(265.8 ** 2 - 784))} A265.8 265.8 0 0 0 -28 ${f(-Math.sqrt(265.8 ** 2 - 784))}Z" fill="#59636D"/><path d="M-28 -264.4 L28 -264.4" stroke="#97A2AE" stroke-width="1"/>`;
  const lip = a => 0.02 + 0.10 * bell(a, 96, 40) + 0.05 * bell(a, -38, 40);
  s += conic(LIP0, 253.4, 240, a => ramp(satin, lip(a)));
  s += conic(253.8, 255.4, 240, a => ramp([[0, '#2A3036'], [1, '#97A2AE']], Math.min(1, 0.25 + 0.8 * bell(a, -30, 50) + 0.6 * bell(a, 34, 40) + 0.3 * bell(a, 110, 50))));
''' + s[b:]
open('gen5.mjs', 'w', encoding='utf-8', newline='\n').write(s); print('ok')
# 5 weak light is a deeper blue (photo 01: green over blue .27 at luminance .01 to .05, .34 at .1, .42 at .15, .53 at .3)
s = open('gen5.mjs', encoding='utf-8').read()
sub("const smooth = u =>", "const deep = (c, k) => c[2] > c[0] ? [c[0] * k, c[1] * k, c[2]] : c;   // k: how much of its green and red a weak blue keeps\nconst smooth = u =>")
sub("add(c, mul(L.col[i], l.w * L.glow * (1 - 0.98 * L.turned[i])))", "add(c, mul(deep(L.col[i], 0.62), l.w * L.glow * (1 - 0.98 * L.turned[i])))")
sub("const cw = tone(mul(L.col[li], 0.16)), cm = tone(mul(L.col[li], 0.55)), cc = tone(add(mul(L.col[li], 1.35), [0.04, 0.05, 0.05]));",
    "const cw = tone(mul(deep(L.col[li], 0.62), 0.16)), cm = tone(mul(deep(L.col[li], 0.80), 0.55)), cc = tone(add(mul(L.col[li], 1.35), [0.02, 0.10, 0.05]));")
sub("s += conic(FACE, 213.2, 240, a => L.wallAt(a, 0.20)) + conic(213, 219.2, 240, a => L.wallAt(a, 0.42))", "s += conic(FACE, 213.2, 240, a => L.wallAt(a, 0.20, 0.70)) + conic(213, 219.2, 240, a => L.wallAt(a, 0.42, 0.82))")
sub("const wallAt = (a, k) => {", "const wallAt = (a, k, dp = 1) => {")
sub("c = add(c, mul(wcol[i], l.w * (bell(a, l.a, 19)", "c = add(c, mul(deep(wcol[i], dp), l.w * (bell(a, l.a, 19)")
open('gen5.mjs', 'w', encoding='utf-8', newline='\n').write(s); print('deep ok')
# 6 the needle's red tip as in the code (#EE281C)
s = open('gen5.mjs', encoding='utf-8').read()
sub('fill="#F0281C"', 'fill="#EE281C"', 2)
# 7 the needle's shadow at its true depth: the share of light it takes away, and at least 0.25. SVG blends encoded values, so the opacity is 1 - (1 - share)^(1/2.2)
sub('fill-opacity="${f(Math.max(0.25, share))}"/>`; }', 'fill-opacity="${f(1 - (1 - Math.min(0.98, Math.max(0.25, share))) ** (1 / 2.2))}"/>`; }')
# 8 the switches' print after photos 08 and 09, the same drawing the plate carries (look\print_preview.mjs, recipe print.rs); the dot on a cap is a dim red-brown
pv = open('../../look/print_preview.mjs', encoding='utf-8').read().replace('\r\n', '\n')
pv = pv[pv.index("const spin ="):pv.index("const Z = +(process.argv[3]")]
assert pv.count("let s = '';") == 1 and pv.count("  s += `<g transform=\"translate(${") == 2
pv = pv.replace("let s = '';", "const out = { '-1': '', 1: '' };").replace("  s += `<g transform=\"translate(${", "  out[side] += `<g transform=\"translate(${")
sub("const ICON = {", "const PRINT = (() => { const CAP = '#727C86', PLATE = '#646E78', DARK = '#0B0C0E';\n" + pv + "return out; })();\nconst ICON = {")
sub('s += `<circle cy="-15" r="1.7" fill="#5A636C"/>`;', 's += `<circle cy="-15" r="1.7" fill="#3A2623"/>`;')
a = s.index("    s += icons[i] === 'auto' ?"); b = s.index("  }).join('');\n}\n", a)
s = s[:a] + "    return s + '</g>';\n" + s[b:].replace("  }).join('');\n}\n", "  }).join('') + PRINT[side];\n}\n", 1)
# 9 the dark satin panel under the dial, between the struts (photo 08)
sub("s += wing(-1, st) + wing(1, st)", "s += `<linearGradient id=\"shr\" x1=\"0\" y1=\"196\" x2=\"0\" y2=\"266\" gradientUnits=\"userSpaceOnUse\"><stop offset=\"0\" stop-color=\"#1A1D21\"/><stop offset=\"0.55\" stop-color=\"#101215\"/><stop offset=\"1\" stop-color=\"#060708\"/></linearGradient><path d=\"M-176 196 L176 196 L234 265.5 L-234 265.5 Z\" fill=\"url(#shr)\"/>`;\n  s += wing(-1, st) + wing(1, st)")
open('gen5.mjs', 'w', encoding='utf-8', newline='\n').write(s); print('6 to 9 ok')
