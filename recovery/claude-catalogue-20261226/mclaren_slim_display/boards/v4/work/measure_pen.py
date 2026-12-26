"""The same measurements on the Penpot exports."""
import sys
import measure as M, measure41 as Q
M.D = 'D:/FH6/dashes/mclaren_slim_display/boards/v4/penpot/meas/'
for what in sys.argv[1:]:
    if what == 'levels':
        Q.levels(); continue
    kind, name = what.split(':')
    z, c, k = Q.KIND[kind]
    if name == 'box':
        print(kind, 'strobe box', M.box(f'v41_{kind}', 0.9 if kind == 'compact' else 1.0)); continue
    r = M.glance(f'v41_{kind}', name, z, c, k)
    bad = [l for l in r.splitlines() if ' no' in l.lower() or 'error' in l.lower()]
    print('##', kind, name, '|', ' / '.join(b[:150] for b in bad) or 'all yes', flush=True)
