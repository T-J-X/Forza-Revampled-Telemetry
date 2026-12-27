import sys,bpy,json,hashlib,math
from pathlib import Path
work,store,camera,record,action=sys.argv[sys.argv.index('--')+1:]
root=Path(work)
out=Path(store)
proof=Path(record)
def digest(f):
    return hashlib.sha256(f.read_bytes()).hexdigest()
assert camera=='Carbon'
name='DriftGlass'
res=[2880,5760]
samples=320
parts=['car']
source=root/'finished'
angles=['0 degrees','-38 degrees','-75 degrees']
photos={
    '01   /   5K   /   -38 degrees': root/'car'/'beauty_1.png',
    '02   /   5K   /   0 degrees': root/'car'/'beauty_0.png',
    '03   /   5K   /   -75 degrees': root/'car'/'beauty_2.png',
    '04   /   Display   /   0 degrees':source/'car_00.png',
    '05   /   Display   /   -38 degrees':source/'car_01.png',
    '06   /   Display   /   -75 degrees':source/'car_02.png',
    '07   /   Display comparison':source/'review.png'
}
info="""Drift Glass    /    Forged carbon coupe    /    Three studio positions
Layout opens on the full 5K render at minus 38 degrees. Home fits it. Use the image selector for the two other 16-bit exposures and the three graded 240 by 480 car sprites. Their backgrounds are transparent.
Modeling shows the 40 editable components. The same geometry is shared by all three scenes, so a change to the car carries over to each view. The world in each scene turns the studio around the car. F12 renders the selected scene at 2880 by 5760 with 320 samples in Cycles.
The car stays upright in these materials tests. The dashboard rotates it with the slip angle and supplies the road, wheel, lights and live data separately. The original exposure leaves room for the highlights, which are graded in the dashboard assets. The separate car proof is a look test and contains no game files.
"""
file=out/(name+'-'+camera+'.blend')
def label(s):return s.replace('_',' ').capitalize()
plans=[]
for part in parts:
    group=root/part
    src=next((group/'blender').glob('look_hero_*.py'))
    config=src.with_suffix('.json')
    data=json.loads(config.read_text(encoding='utf8'))
    assert data['frame']['res']==res and data['samples']==samples
    count=len(data['rigs'])
    rows=(group/'verified.sha256').read_text(encoding='utf-8-sig').splitlines()
    assert count==len(rows)==len(list(group.glob('beauty_?.png')))
    for ln in rows:
        h,n=ln.split('  ',1)
        assert digest(group/n)==h.lower()
    for k in range(count):
        mark='Carbon   /   '+angles[k]
        plans.append((f'{len(plans)+1:02d}   /   '+mark,src,config,k,data))
assert len(plans)==3 and len(data['parts'])==40 and all(not r['lights'] for r in data['rigs'])
if action=='pack':
    assert not file.exists()
    original=list(sys.argv)
    for j,(name,src,config,k,data) in enumerate(plans):
        script=src.read_text(encoding='utf8')
        setup,cut,rest=script.partition("for i, r in enumerate(P['rigs']):")
        assert cut and 'sc = reset()' in setup
        if j==0:
            loaded=set()
            for item in data['materials']+data['rigs']:
                for key,val in list(item.items()):
                    if isinstance(val,str) and val.lower().endswith('.png'):
                        path=root/'car'/Path(val.replace(chr(92),'/')).name
                        assert path.exists(),str(path)
                        item[key]=str(path)
                        loaded.add(path.name)
            assert loaded=={'tent.png','flakes.png','forged_carbon_v3b_direction.png'},loaded
            data['out']=str(out)
            line=next(v for v in setup.splitlines() if v.startswith('ARGS = json.load'))
            setup=setup.replace(line,'ARGS = SCENE_INPUT')
            # Every carbon scene uses the custom world. Avoid embedding Blender's
            # unused fallback world when the custom texture is present.
            fallback=next(l for l in setup.splitlines() if l.strip().startswith('studio_world(sc, max(') and "'studio.exr'" in l)
            setup=setup.replace(fallback,'    assert r.get("env_picture")')
            ns={'__name__':'__main__','__file__':str(src),'SCENE_INPUT':data}
            exec(compile(setup,str(src),'exec'),ns)
            sc=ns['sc']
        else:
            sc=bpy.data.scenes[plans[0][0]].copy()
            bpy.context.window.scene=sc
            assert bpy.context.scene==sc
        ns['rig'](sc,data['rigs'][k])
        sc.name=name
        sc.use_fake_user=True
        sc.camera.data.passepartout_alpha=1.0
        sc.render.filepath=f'//proof/{camera}-{j+1:02d}-'
        sc.render.image_settings.file_format='PNG'
        sc.render.image_settings.color_mode='RGBA'
        sc.render.image_settings.color_depth='16'
        sc.render.image_settings.compression=15
        sc['scene_input']=digest(config)
        sc['light_index']=k
        sc['forge_revision']=root.name
        sc['display_revision']=root.name
        sc['illumination_pass']=name
        if sc.world:sc.world.name=name
        for ob in sc.objects:ob.select_set(False)
        bpy.context.view_layer.objects.active=None
        print('Packed scene',name,len(sc.objects),'objects',flush=True)
    sys.argv=original
    bpy.context.window.scene=bpy.data.scenes[plans[0][0]]
    images=[]
    for i,(name,path) in enumerate(photos.items()):
        im=bpy.data.images.load(str(path),check_existing=False)
        im.name=name
        im.use_fake_user=True
        im.pack()
        im.filepath='//embedded/'+path.name
        images.append(im)
    for scr in bpy.data.screens:
        for area in scr.areas:
            if area.type=='VIEW_3D':
                sp=area.spaces.active
                sp.region_3d.view_perspective='CAMERA'
                sp.region_3d.view_camera_zoom=15
                sp.overlay.show_overlays=False
                sp.shading.type='SOLID'
                sp.shading.light='STUDIO'
                sp.shading.color_type='SINGLE'
                sp.shading.single_color=(.39,.40,.42)
                sp.shading.show_cavity=True
                sp.shading.cavity_type='BOTH'
            if area.type=='IMAGE_EDITOR' and scr.name.startswith('Rendering'):area.spaces.active.image=images[1]
        if scr.name=='Layout':
            area=max((a for a in scr.areas if a.type=='VIEW_3D'),key=lambda a:a.width*a.height)
            area.type='IMAGE_EDITOR'
            area.spaces.active.image=images[0]
    guide=bpy.data.texts.new('Read me')
    guide.write(info+'\nAll inspection images are embedded. No startup script is required.\n')
    bpy.ops.file.pack_all()
    for im in bpy.data.images:
        if im.source=='FILE' and im.packed_file:
            im.filepath='//embedded/'+Path(im.filepath).name
    bpy.context.preferences.filepaths.save_version=0
    bpy.ops.wm.save_as_mainfile(filepath=str(file),compress=True,relative_remap=False)
elif action=='verify':
    bpy.ops.wm.open_mainfile(filepath=str(file),load_ui=True,use_scripts=False)
else:raise ValueError(action)
assert len(bpy.data.scenes)==len(plans),len(bpy.data.scenes)
assert any(a.type=='IMAGE_EDITOR' and a.spaces.active.image and a.spaces.active.image.name.startswith('01') for a in bpy.data.screens['Layout'].areas),'layout'
assert any(a.type=='VIEW_3D' for a in bpy.data.screens['Modeling'].areas),'modeling'
scenes=[]
for name,src,config,k,data in plans:
    sc=bpy.data.scenes[name]
    assert [sc.render.resolution_x,sc.render.resolution_y]==res
    assert sc.render.resolution_percentage==100 and sc.cycles.samples==samples
    assert sc.camera.data.type=='ORTHO' and sc.render.engine=='CYCLES'
    assert sc['scene_input']==digest(config) and sc['light_index']==k
    mesh=[o for o in sc.objects if o.type=='MESH']
    assert len({o.name for o in mesh})==40
    sky=[n for n in sc.world.node_tree.nodes if n.type=='TEX_ENVIRONMENT']
    assert len(sky)==1 and sky[0].image.packed_file
    assert hashlib.sha256(sky[0].image.packed_file.data).hexdigest()==digest(root/'car'/'tent.png')
    rotations=[n.inputs['Rotation'].default_value[2] for n in sc.world.node_tree.nodes if n.type=='MAPPING']
    assert abs((rotations or [0.0])[0]-data['rigs'][k]['hdri_rot'])<1e-5
    assert abs(sc.view_settings.exposure-data['rigs'][k]['exposure'])<1e-5
    assert len(mesh)==len(data['parts']),(name,len(mesh),len(data['parts']))
    assert all(any(o.name.split('.')[0]==p['name'] for o in mesh) for p in data['parts']),(name,[o.name for o in mesh])
    assert len([o for o in sc.objects if o.type=='LIGHT'])==len(data['rigs'][k]['lights'])
    assert all(len(o.data.polygons)>0 and len(o.data.materials)>0 for o in mesh)
    scenes.append(dict(name=name,meshes=len(mesh),faces=sum(len(o.data.polygons)for o in mesh),lights=len(data['rigs'][k]['lights']),resolution=res,samples=sc.cycles.samples,source=digest(config)))
assert len(bpy.data.meshes)==40,len(bpy.data.meshes)
assert not any(i.name=='studio.exr' and i.packed_file for i in bpy.data.images)
for required in ['flakes.png','forged_carbon_v3b_direction.png']:
    assert any(im.packed_file and hashlib.sha256(im.packed_file.data).hexdigest()==digest(root/'car'/required) for im in bpy.data.images if im.name.startswith(required)),required
signed={}
for name,path in photos.items():
    im=bpy.data.images[name]
    assert im.packed_file,name
    assert hashlib.sha256(im.packed_file.data).hexdigest()==digest(path),name
    if '5K' in name:assert list(im.size)==res
    signed[name]=dict(sha256=digest(path),dimensions=list(im.size))
loose=[i.name for i in bpy.data.images if i.source=='FILE' and i.users and not i.packed_file]
assert not loose,loose
if action=='verify':
    record={'file':file.name,'sha256':digest(file),'scenes':scenes,'pictures':signed,'loose_images':loose}
    file.with_suffix('.json').write_text(json.dumps(record,indent=2)+'\n')
print(action,len(scenes),'editable scenes',len(signed),'signed pictures',len(loose),'loose references',str(file),flush=True)
