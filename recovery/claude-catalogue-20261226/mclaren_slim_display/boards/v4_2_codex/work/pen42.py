"""Records the v4.2 boards as named layers for the Penpot page: hood:cruise slim:shift fold:50 un:200 ..."""
import json, os, sys, time
import numpy as np
from PIL import Image
import pen_layers as P
import hw, compose, v41, v42h
from hw import *
real = dict(lay=v42h.lay, logo=v42h.logo, paste=v42h.paste, save=v42h.save)
P.NAMES.update({'h42q': 'Drift, lap, car data', 'h42w': 'Tyre temperatures', 'h42': 'Rev band, shift bar, gear, speed', 'h42t': 'Limiter lamp', 's42': 'Shift bar, scale, gear, speed', 's42t': 'Limiter lamp'})


def patch(on):
    for k, v in (dict(lay=P.lay, logo=P.logo, paste=P.paste, save=P.save) if on else real).items():
        setattr(v42h, k, v)


def write(i):
    json.dump(dict(id=i, w=1480, h=412, x0=-740, y0=-206, layers=P.R['layers']), open(P.PEN + i + '.json', 'w', encoding='utf-8'), ensure_ascii=False)
    return i, [(l['kind'][0], l['name'][:20]) for l in P.R['layers']]


def housing(name, fn, label):
    c = v42h.cached(name, fn); P.R['tracked'] = True; P.flush(c, label)


def picture(name, rgb, x=-740, y=-206):
    E = encode(down(rgb)); al = E.max(-1); al = np.where(al < 0.8 / 255, 0, al)
    ys, xs = np.where(al > 0)
    if len(ys) == 0: return
    a, b, c, d = ys.min(), ys.max() + 1, xs.min(), xs.max() + 1
    P.put_image(name, np.dstack([E / np.maximum(al, 1e-6)[..., None], al])[a:b, c:d], x + c, y + a)


def hood(name, strobe, tag):
    i = f'v42_hood_{tag}'; P.R.update(id=i, layers=[], tracked=True, base='Plate'); patch(True)
    housing('shell42', v42h.shell42, 'Housing: carbon cowl, Alcantara cheeks')
    p = v42h.screen42(name, strobe, tag=tag); P.flush(p, 'Plate'); patch(False)
    return write(i)


def slim(name, strobe, tag):
    i = f'v42_slim_{tag}'; patch(False); q = v42h.strip42(name, strobe, tag)
    m = q.rgb.copy(); m[:int((166 + 206) * hw.SS)] = 0
    P.R.update(id=i, layers=[], tracked=True, base='Plate')
    housing('head42b', v42h.head42, 'Housing: folded head, carbon')
    picture('Mirror in the gloss ledge', m)
    patch(True); p = v42h.strip42(name, strobe, tag); p.rgb[int((166 + 206) * hw.SS):] = 0; P.flush(p, 'Plate'); patch(False)
    return write(i)


def fold(th):
    i = f'v42_fold_{int(th):02d}'; patch(False); rgb, a = v42h.fold42(th)
    P.R.update(id=i, layers=[], tracked=True, base='Plate')
    E, al = encode(down(rgb)), down(a[..., None])[..., 0]; al = np.maximum(al, E.max(-1))
    P.put_image(f'Body turned {int(th)} degrees, both screens on it', np.dstack([E / np.maximum(al, 1e-6)[..., None], al]), -740, -206)
    return write(i)


def unroll(ms):
    i = f'v42_unroll_{int(ms):03d}'; t = np.clip(ms / 450.0, 0, 1); e = float(1 - (1 - t) ** 2.2) if t < 1 else 1.0
    side = float(np.clip((ms - 330) / 170.0, 0, 1)); bar = float(np.clip((ms - 330) / 120.0, 0, 1))
    P.R.update(id=i, layers=[], tracked=True, base='Plate')
    housing('shell42', v42h.shell42, 'Housing: carbon cowl, Alcantara cheeks')
    if side > 0.01:
        patch(False); a = v42h.screen42('cruise', True, e, side, bar, 'ua'); b = v42h.screen42('cruise', True, e, 0.0, bar, 'ub'); picture('Side panels fading in', np.clip(a.rgb - b.rgb, 0, 1))
    patch(True); p = v42h.screen42('cruise', True, e, 0.0, bar, f'u{int(ms)}'); P.flush(p, 'Plate'); patch(False)
    return write(i)


if __name__ == '__main__':
    for a in sys.argv[1:]:
        t0 = time.time(); k, n = a.split(':'); off = n == 'limiter_off'; st = 'limiter' if off else n
        r = dict(hood=lambda: hood(st, not off, n), slim=lambda: slim(st, not off, n), fold=lambda: fold(float(n)), un=lambda: unroll(float(n)))[k]()
        print(*r, f'{time.time() - t0:.0f} s', flush=True)
