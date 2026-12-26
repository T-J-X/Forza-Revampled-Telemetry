import cProfile, pstats, render as R, io, time
t=time.time(); R.common(); print("common", round(time.time()-t,1))
p=cProfile.Profile(); p.enable(); R.compose(R.STATES["02_mid_cruise"],"white"); p.disable()
s=io.StringIO(); pstats.Stats(p,stream=s).sort_stats("cumulative").print_stats(18); print("\n".join(l[:120] for l in s.getvalue().splitlines()[4:30]))
