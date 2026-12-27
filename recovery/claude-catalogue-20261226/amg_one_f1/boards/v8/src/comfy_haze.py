# comfy_haze.py <out dir> <seed> [seed ...]: the haze plate, SDXL txt2img over the local ComfyUI API (look-dev; the recipe follows in asset-forge)
import sys, json, time, urllib.request as u, urllib.parse as p, os
B = 'http://127.0.0.1:8188'; out = sys.argv[1]; seeds = [int(s) for s in sys.argv[2:]]
POS = 'macro photograph of fine dust motes and thin drifting mist in still air, soft wispy smoke, side lit, pure black background, even density, monochrome, deep detail, high dynamic range'
NEG = 'text, watermark, logo, frame, objects, people, lamp, light source, lens flare, beam, colour, blue, orange, stars, galaxy, space, clouds in sky, landscape, blur, cartoon, vignette'
def post(path, d): return json.loads(u.urlopen(u.Request(B + path, json.dumps(d).encode(), {'Content-Type': 'application/json'}), timeout=30).read() or b'{}')
def graph(seed): return {
 '1': {'class_type': 'CheckpointLoaderSimple', 'inputs': {'ckpt_name': 'sd_xl_base_1.0.safetensors'}}, '2': {'class_type': 'CLIPTextEncode', 'inputs': {'text': POS, 'clip': ['1', 1]}}, '3': {'class_type': 'CLIPTextEncode', 'inputs': {'text': NEG, 'clip': ['1', 1]}},
 '4': {'class_type': 'EmptyLatentImage', 'inputs': {'width': 1344, 'height': 768, 'batch_size': 1}}, '5': {'class_type': 'KSampler', 'inputs': {'model': ['1', 0], 'positive': ['2', 0], 'negative': ['3', 0], 'latent_image': ['4', 0], 'seed': seed, 'steps': 30, 'cfg': 6.0, 'sampler_name': 'dpmpp_2m', 'scheduler': 'karras', 'denoise': 1.0}},
 '6': {'class_type': 'VAEDecodeTiled', 'inputs': {'samples': ['5', 0], 'vae': ['1', 2], 'tile_size': 512, 'overlap': 64, 'temporal_size': 64, 'temporal_overlap': 8}}, '7': {'class_type': 'SaveImage', 'inputs': {'images': ['6', 0], 'filename_prefix': 'amg_one_haze_%d' % seed}}}
for s in seeds:
    t = time.time(); pid = post('/prompt', {'prompt': graph(s)})['prompt_id']
    while True:
        h = json.loads(u.urlopen(B + '/history/' + pid, timeout=30).read())
        if pid in h: break
        if time.time() - t > 240: raise SystemExit('timeout')
        time.sleep(1)
    im = [i for o in h[pid]['outputs'].values() for i in o.get('images', [])]
    if not im: print('no image', h[pid].get('status')); continue
    open('%s/haze_%d.png' % (out, s), 'wb').write(u.urlopen(B + '/view?' + p.urlencode({k: im[0][k] for k in ('filename', 'subfolder', 'type')}), timeout=60).read()); print('SAVED haze_%d %.1f s' % (s, time.time() - t))
post('/free', {'unload_models': True, 'free_memory': True}); print('models freed')
