"""The cruise picture with two plates at 1:1, one above the other."""
import sys; E14 = "."; sys.argv = ["x", "."]; exec(open("board13.py").read().split('if __name__')[0])
ims = [one(("cruise", [rgba(p)] * 3))[1] for p in ("pa1.png", "pb0.png")]; save(np.concatenate([i[60:560, 40:1360] for i in ims], 0), "two.png")
