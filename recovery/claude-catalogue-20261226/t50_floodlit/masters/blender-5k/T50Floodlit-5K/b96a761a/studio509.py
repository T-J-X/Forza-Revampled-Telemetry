import sys,bpy,json,hashlib,math
from pathlib import Path
work,store,camera,record,action=sys.argv[sys.argv.index('--')+1:]
root=Path(work)
out=Path(store)
proof=Path(record)
def digest(f):
    return hashlib.sha256(f.read_bytes()).hexdigest()
if camera=='Classic':
    name='AmgMbuxClassic'
    res=[5760,2240]
    samples=384
    parts=['metal','mirror','on_page_shadow','in_wells_shadow']
    source=root/'finished'
    photos={
        '01   /   Classic at 118 mph':proof/'case/AmgMbuxClassic/race_02_mid_cruise_crop.png',
        '02   /   Frame and dials   /   5K':source/'plate.png',
        '03   /   Open display   /   5K':source/'plate_open.png',
        '04   /   Open at 118 mph':proof/'open/AmgMbuxClassic/race_02_mid_cruise_crop.png',
        '05   /   Limiter':proof/'case/AmgMbuxClassic/h2_limiter_held_crop.png',
        '06   /   Metal   /   5K':root/'metal/beauty_0.png',
        '07   /   Glass   /   5K':root/'mirror/beauty_0.png'}
    info="""AMG MBUX Classic    /    Framed and open
Layout opens on the runtime preview at 118 mph. Use the image selector to see the 5K framed and open hardware in 02 and 03. Home fits a selected image.
Modeling shows the editable geometry. The four scenes contain the metal, the reflection and the two shadow catchers used by the dashboard. F12 renders the selected scene at 5760 by 2240 in Cycles at 384 samples. The shadow images store visibility as alpha. Display their alpha channel to inspect them.
The still hardware in 02 and 03 was assembled at native resolution from all four renders and the saved dusk landscape. The kit draws the live readouts, light and needles. The inspection images include the original telemetry preview separately.
"""
elif camera=='Floodlit':
    name='T50Floodlit'
    res=[5952,2432]
    samples=320
    parts=['housing']
    source=root/'finished'
    photos={
        '01   /   T50 at 118 mph':proof/'base/T50Floodlit/race_02_mid_cruise_crop.png',
        '02   /   Key 0   /   5K':source/'housing_k0.png',
        '03   /   Key 1   /   5K':source/'housing_k1.png',
        '04   /   Key 2   /   5K':source/'housing_k2.png',
        '05   /   Low limit':proof/'low/T50Floodlit/h2_limiter_held_crop.png',
        '06   /   High limit':proof/'high/T50Floodlit/h2_limiter_held_crop.png',
        '07   /   Limiter':proof/'base/T50Floodlit/race_03_redline_strobe_crop.png'}
    info="""T50 Floodlit    /    Dashboard housing
Layout opens on the assembled dash at 118 mph. The image selector holds the three native 5K plates as 02 to 04, then low and high rev limits and the standard limiter test. Home fits a selected image.
Modeling opens on the editable housing. Use the scene selector to choose its three lighting setups. F12 renders the current 43-part housing at 5952 by 2432 in Cycles at 320 samples. The finished plates include the studio grade and the sewn strip from its separate suede detail passes. The live readouts, needle, blocks and dial lighting are supplied by the telemetry renderer.
"""
else:raise ValueError(camera)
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
        mark=label(part)+(' '+str(k+1) if count>1 else '')
        plans.append((f'{len(plans)+1:02d}   /   '+mark,src,config,k,data))
assert len(plans)==(4 if camera=='Classic' else 3)
if action=='pack':
    assert not file.exists()
    original=list(sys.argv)
    for j,(name,src,config,k,data) in enumerate(plans):
        script=src.read_text(encoding='utf8')
        setup,cut,rest=script.partition("for i, r in enumerate(P['rigs']):")
        assert cut and 'sc = reset()' in setup
        if j:
            setup=setup.replace('sc = reset()',"""sc = bpy.data.scenes.new('Unassigned pass')
bpy.context.window.scene = sc
sc.frame_set(1)
assert bpy.context.scene==sc""")
        sys.argv=[str(src),'--',str(config)]
        ns={'__name__':'__main__','__file__':str(src)}
        exec(compile(setup,str(src),'exec'),ns)
        sc=ns['sc']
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
    assert len(mesh)==len(data['parts']),(name,len(mesh),len(data['parts']))
    assert all(any(o.name.split('.')[0]==p['name'] for o in mesh) for p in data['parts']),(name,[o.name for o in mesh])
    assert len([o for o in sc.objects if o.type=='LIGHT'])==len(data['rigs'][k]['lights'])
    assert all(len(o.data.polygons)>0 and len(o.data.materials)>0 for o in mesh)
    scenes.append(dict(name=name,meshes=len(mesh),faces=sum(len(o.data.polygons)for o in mesh),lights=len(data['rigs'][k]['lights']),resolution=res,samples=sc.cycles.samples,source=digest(config)))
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
