"""Assemble the look test from the recipe's own scripts: python make_final.py <out.py> [--dry]"""
import sys
old = open("look3/final_before_sets.py", encoding="utf-8").read()
pre = old[:old.index("# The cell body:")]
body = open("port/body.py", encoding="utf-8").read()
scene = open("port/scene.py", encoding="utf-8").read()
cut = scene.index("rest(0)\nlit('light_a'")
stub = open("port/stub.py", encoding="utf-8").read() if "--dry" in sys.argv else ""
s = pre + body + "\n" + scene[:cut] + open("look3_extras.py", encoding="utf-8").read().replace("def to_npy(folder):", stub + "\ndef to_npy(folder):" if stub else "def to_npy(folder):")
if stub:
    s = s.replace("\n# ---- shapes\n", "\n" + stub + "\n# ---- shapes\n", 1)
compile(s, "final", "exec"); open(sys.argv[1], "w", encoding="utf-8", newline="\n").write(s); print(sys.argv[1], len(s.splitlines()), "lines")
