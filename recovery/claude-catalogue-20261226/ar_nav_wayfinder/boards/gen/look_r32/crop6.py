import sys, os, numpy as np, cv2
sys.argv = ['comp5.py', 'r3', 'look3.json', 'x']
exec(open('comp5.py').read().split("if __name__")[0])
C = dict(gear='4', speed=131, rpm=1.0, k=.00167, tint=CYN, gate=True, dist=30, delta='−0.61', bead=True)
A = dict(gear='5', speed=112, rpm=.55, k=.00167, tint=CYN, gate=True, dist=30, delta='−0.42')
out('v6_2x_limiter', frame(C)); out('v6_2x_cruise', frame(A)); print('ok')
