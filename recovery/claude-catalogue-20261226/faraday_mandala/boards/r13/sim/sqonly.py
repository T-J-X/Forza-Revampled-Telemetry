import sys; sys.argv = [sys.argv[0], ".", "pan", "pa1.png"]; exec(open("panels13.py").read().rsplit('\nif __name__', 1)[0])
if __name__ == "__main__":
    J = job("sq")[1]; pb = pitch(fig(400, 960, 1.0, 110)); q = pitch(J); print("photo 1b cell %.1f px, ours %.1f" % (pb, q)); cr = lambda a: a[:430, :430] if a.shape[0] >= 430 else np.pad(a, ((5, 5), (5, 5), (0, 0)))[:430, :430]
    save(np.concatenate([fig(393, 950, q / pb)[:430, :430], np.zeros((430, 10, 3)), cr(J)], 1), "pan/photo_sq.png")
