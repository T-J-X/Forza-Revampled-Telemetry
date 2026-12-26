"""throttle.png: how far the ink runs to the centre (eps = what is left of the swing) at lift, cruise and full throttle, for four gears"""
import sys, numpy as np; from PIL import Image
O = sys.argv[1]; sys.argv = ['hd_r3.py', O, 'none']; sys.path.insert(0, 'D:/FH6/dashes/harmonograph_drive/boards/gen'); import hd_r3 as H
R = 168; n = 2 * (R + H.PAD); G = [('1', 4.956), ('2', 2.992), ('4', 1.658), ('6', 1.048)]; W = Image.new('RGB', (n * len(G), n * 3)); X, Y = np.meshgrid(np.arange(n) + .5 - n / 2, np.arange(n) + .5 - n / 2); worst = []
for r, eps in enumerate((.15, .30, .45)):
    for i, (g, k) in enumerate(G):
        z = H.harmono(k, H.ink_turns(k, 32), 1.6, .70, .30, .3, eps=eps); m = H.ink_layer(z, R, 1.55, .24); er = np.hypot(X - z[0].real * R, Y - z[0].imag * R).astype(H.F); a = H.LIVE['ink'] * (.8 * (m + H.gblur(m, 5.0) * .16))[..., None]
        a += H.LIVE['pen'] * (.3 * np.exp(-(er / 10) ** 2))[..., None]; H.mix(a, np.clip(5.2 - er, 0, 1), H.LIVE['pen']); W.paste(Image.fromarray((H.enc(a) * 255 + .5).astype('uint8')), (i * n, r * n))
        c = m[n // 2 - 40:n // 2 + 40, n // 2 - 40:n // 2 + 40]; worst.append((eps, g, round(float((c > .9).mean()), 2)))
W.save(f'{O}/throttle.png'); print('share of the 80 px centre that is solid ink:', worst)
