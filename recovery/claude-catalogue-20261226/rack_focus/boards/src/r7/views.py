from comp import *
CAR = dict(limiter=8680.0, shift=7800.0)
STATES = {  # rpm, gear, mph, g (lateral, longitudinal), throttle, brake, first tile, tyres (deg F, step), lamps
 '01': dict(rpm=3200, gear='4', mph='58', g=(.08, -.05), thr=.22, brk=0, first=('power', 96, 412), tyres=[(178, 0), (180, 0), (176, 0), (177, 0)], lamps=''),
 '02': dict(rpm=7420, gear='4', mph='112', g=(.12, .30), thr=1, brk=0, first=('power', 398, 412), tyres=[(184, 0), (186, 0), (196, 0), (198, 0)], lamps=''),
 '03': dict(rpm=7850, gear='4', mph='118', g=(.10, .34), thr=1, brk=0, first=('lap', '1:23.46', '-0.21', 3, 4), tyres=[(186, 0), (188, 0), (201, 0), (203, 0)], lamps=''),
 '04L': dict(rpm=8650, gear='4', mph='121', g=(.06, .20), thr=1, brk=0, first=('lap', '1:24.10', '-0.18', 3, 4), tyres=[(187, 0), (189, 0), (204, 0), (206, 0)], lamps=''),
 '04': dict(rpm=6200, gear='3', mph='74', g=(-.96, -.58), thr=.30, brk=.62, first=('lap', '0:41.08', '+0.34', 3, 4), tyres=[(191, 0), (196, 0), (214, 1), (236, 3)], lamps='ST'),
}
STEP = {0: MUTED, 1: AMBER, 3: WARN}
VIEWS = {
 'cockpit': dict(box=[-720, -320, 1440, 560], dy=0, anchor=(1920, 1835), rail=-256, k=1.0, cuts=dict(rail=(-664, -304), stone=(-704, -262), wells=(-670, -170)),
   gear=(-330, 60, 250), speed=(-40, 60, 112), unit=(-40, 100, 20), cue=(-402, 81, 144, 10), bar=dict(c=(0, 157), size=(1336, 24), x0=-660, pitch=22.0678, w=18.07, h=14), nums=(194, 20),
   mark=(138, 36), dish=(136, 45), dg=36, ball=5.5, gval=(314, 61, 44), pedals=[(399, 49), (439, 49)], pw=16, ph=84, pvals=[(478, 42, 44), (478, 102, 44)], pright=628, first=(76, -174), firstr=328, gap=(76, -70),
   seats=[(423, -145), (525, -145), (423, -97), (525, -97)], tyres=(376, -176), rows=(578, 16), lamps=[(-650, y) for y in (-150, -80, -10, 60)], tiles=[(60, -200, 344, -50), (360, -200, 644, -50), (60, -34, 344, 124), (360, -34, 644, 124)],
   labels=dict(g=(76, -10), inp=(376, -10)), iris=-492, brand=(527, 26, 176), gearw=0),
 'hood': dict(box=[-880, -302, 1760, 400], dy=82, anchor=(1920, 1760), rail=-256, k=1.0, cuts=dict(rail=(-864, -302), stone=(-880, -262), wells=(-842, -200)),
   gear=(-120, -34, 168), speed=(186, -34, 96), unit=(198, -34, 20), cue=(-178, -18, 116, 9), bar=dict(c=(.4, 37), size=(857, 22), x0=-420, pitch=14.05, w=11.05, h=12), nums=(70, 16),
   mark=(20, 34), dish=(560, -137), dg=36, ball=5.5, gval=(816, -115, 44), pedals=[(513, -12), (553, -12)], pw=16, ph=84, pvals=[(592, -20, 44), (592, 40, 44)], pright=834, first=(-837, -178), firstr=-520, gap=(-520, -118),
   seats=[(-800, -51), (-698, -51), (-800, -3), (-698, -3)], tyres=(-837, -84), rows=(-645, 16), lamps=[(-410, y) for y in (-166, -119, -72, -25)], tiles=[],
   labels={}, iris=-692, brand=(727, 26, 176), gearw=0),
 'compact': dict(box=[-600, -314, 1200, 540], dy=44, anchor=(1920, 1835), rail=-256, k=1.08, cuts=dict(rail=(-560, -308), stone=(-600, -262), wells=(50, -158)),
   gear=(-424, 60, 208), speed=(-56, 60, 116), unit=(-58, -84, 42), cue=(-494, 71, 140, 10), bar=dict(c=(-2, 171), size=(1096, 34), x0=-540, pitch=18, w=14, h=22), nums=None,
   mark=(148, 46), dish=(150, -58), dg=57.6, ball=10, gval=(398, -40, 60), pedals=[(456, -58), (514, -58)], pw=26, ph=134, pvals=None, first=None, firstr=0,
   seats=[], tyres=None, rows=None, lamps=[], tiles=[], labels={}, iris=-531.4, brand=(540, 42, 330), gearw=0, words=(-536, 141)),
}
