"""Runs the recipe's Blender scenes against a stand-in for bpy: finds wrong names and calls, renders nothing. python drytest.py"""
import sys,types,math,json,re,io
from unittest.mock import MagicMock
import numpy as np
class Vector:
    def __init__(s,v): s.v=np.array([float(x) for x in v])
    x=property(lambda s:s.v[0]); y=property(lambda s:s.v[1]); z=property(lambda s:s.v[2])
    def __add__(s,o): return Vector(s.v+o.v)
    def __sub__(s,o): return Vector(s.v-o.v)
    def __mul__(s,k): return Vector(s.v*float(k))
    __rmul__=__mul__
    def __neg__(s): return Vector(-s.v)
    def __iter__(s): return iter(s.v)
    def __getitem__(s,i): return s.v[i]
    def __len__(s): return 3
    def cross(s,o): return Vector(np.cross(s.v,o.v))
    def normalized(s): return Vector(s.v/np.linalg.norm(s.v))
    def to_track_quat(s,*a): return MagicMock()
class Matrix:
    def __init__(s,rows): s.m=np.array([list(r) for r in rows])
    def transposed(s): return Matrix(s.m.T)
    def to_quaternion(s): return ('q',s.m)
    def to_euler(s,*a): return ('e',s.m)
class Nodes(list):
    def new(s,kind):
        n=MagicMock(); n.type={'ShaderNodeEmission':'EMISSION','ShaderNodeMapping':'MAPPING'}.get(kind,kind); s.append(n); return n
    def __getitem__(s,k): return list.__getitem__(s,k) if isinstance(k,int) else MagicMock()
    def get(s,k): return MagicMock()
def material(name):
    m=MagicMock(); m.node_tree.nodes=Nodes(); return m
bpy=MagicMock(); bpy.data.materials.new=material; mu=types.ModuleType('mathutils'); mu.Vector=Vector; mu.Matrix=Matrix; mu.Euler=MagicMock(); mu.Quaternion=MagicMock()
sys.modules.update({'bpy':bpy,'mathutils':mu,'bmesh':MagicMock()})
D='C:/Users/Terry/Documents/fh6-worktrees/carplay_island/tools/asset-forge/src/recipes/'
body=lambda f: re.search(r'r#"\n(.*?)\n"#;',io.open(f,encoding='utf-8').read(),re.S).group(1)
common=dict(out='x',seed=1,samples=64,scale=4,swings=[0.0,-25.0,25.0],cabin='c.png',exposure=-3.0)
A={'glass':dict(common,pane=[0,18,426,396,58],bar=[0,290,184,40],pane_px=[446,416],bar_px=[208,64],inset=16,light=12,light_px=[84,64],light_out=28,side=1.0,roll=15.0,drop=13.0,
   lights=[['soft_w',True],['soft_c',True],['line_w',True],['line_c',True],['key',True],['room',True],['ceiling',True],['cabin',False]]),
   'dial':dict(common,exposure=-4.1,dials=[['speed',-472.0,30.0],['rev',472.0,30.0]],ro=204.4,ri=131.6,span=500,light='full',edge_light=1.0)}
for n in ('glass','dial'):
    s=body(D+'mod.rs')+'\n'+body(D+'carplay_island/scene.rs')+'\n'+body(D+f'carplay_island/{n}.rs')
    # what the prelude reads: its own ARGS
    shots=[]; g={'__name__':'__main__'}
    s=re.sub(r'^ARGS\s*=.*$','ARGS = __import__("json").loads(%r)'%json.dumps(A[n]),s,flags=re.M)
    s=s.replace("\nworld = bpy.data.worlds.new('room')","\ndef save(sc, path): SHOTS.append(path)\nworld = bpy.data.worlds.new('room')")
    g['SHOTS']=shots
    try: exec(compile(s,n,'exec'),g)
    except SystemExit: pass
    print(n,len(shots),'pictures:',' '.join(p.replace('\\','/').split('/')[-1] for p in shots)); print('   lamps:',{k:len(v) for k,v in g['LAMPS'].items()})
