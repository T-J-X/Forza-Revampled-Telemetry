"""All glance checks on the Penpot exports, at every size the car can give the board. Prints only what misses."""
import glob, os, shutil, sys
import measure as M, measure41 as Q
P = 'D:/FH6/dashes/mclaren_slim_display/boards/v4/penpot/'
for f in glob.glob(P + 'export/*.png'):
    shutil.copyfile(f, P + 'meas/v41_' + os.path.basename(f))
M.D = P + 'meas/'
S = {'cockpit': (('idle', 'cruise', 'build', 'shift', 'limiter', 'drift', 'brake', 'early', 'na', 'ev'), (1.0, 0.84, 0.74)),
     'hood': (('idle', 'cruise', 'shift', 'limiter', 'drift'), (1.0,)), 'slim': (('idle', 'cruise', 'shift', 'limiter'), (1.0,)),
     'compact': (('idle', 'cruise', 'shift', 'limiter'), (0.438, 0.674))}
for kind in (sys.argv[1:] or S):
    names, sizes = S[kind]
    z, c, _ = Q.KIND[kind]
    for k in sizes:
        for n in names:
            r = M.glance(f'v41_{kind}', n, z, c, k)
            bad = [l for l in r.splitlines() if ' no' in l.lower()]
            print(kind, k, n, '|', ' / '.join(b[:150] for b in bad) or 'all yes', flush=True)
print('finished')
