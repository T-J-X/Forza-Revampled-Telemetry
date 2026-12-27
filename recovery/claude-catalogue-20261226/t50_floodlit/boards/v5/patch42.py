# patch42.py: two small things the first code render showed (12-22 17:35), here first and with the same numbers as plates.rs and dial.rs:
# 1 the two lines on the wall's lip pale after their green has risen, so they stay as blue as on photo 01 (green .70 of blue; it was .83)
# 2 nothing of the needle's foot shows in the gap between the gear cap and its ring
s = open('gen5.mjs', encoding='utf-8').read().replace('\r\n', '\n')
def sub(a, b, n=1):
    global s
    assert s.count(a) == n, (s.count(a), a[:90]); s = s.replace(a, b)
sub("const wallLine = (a, share) => { const c = wallSum(a), m = Math.max(...c), p = c.map(v => v + (m - v) * 0.2); return lin([p[0] * share, p[1] * share * 0.65 / 0.42, p[2] * share]); };",
    "const wallLine = (a, share) => { const w = wallSum(a), c = [w[0], w[1] * 0.65 / 0.42, w[2]], m = Math.max(...c); return lin(c.map(v => (v + (m - v) * 0.2) * share)); };")
sub("  if (L.t > 0) { const c = L.ring, w = L.t >= 1 ? 6 : 4.5; s += L.t >= 1 ?",
    "  if (L.t > 0) s += `<path d=\"${arc(K.cap + 1.8, 0, Math.max(2, 359.5 * L.t))}\" fill=\"none\" stroke=\"#000\" stroke-width=\"3.4\"/>`;\n  if (L.t > 0) { const c = L.ring, w = L.t >= 1 ? 6 : 4.5; s += L.t >= 1 ?")
open('gen5.mjs', 'w', encoding='utf-8', newline='\n').write(s); print('ok')
