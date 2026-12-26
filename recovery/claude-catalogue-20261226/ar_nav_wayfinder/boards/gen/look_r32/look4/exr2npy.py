import bpy, sys, os, numpy as np
for p in sys.argv[sys.argv.index('--') + 1:]:
    for f in sorted(os.listdir(p)):
        if f.endswith('.exr'):
            im = bpy.data.images.load(os.path.join(p, f)); im.colorspace_settings.name = 'Non-Color'
            w, h = im.size
            a = np.empty(w * h * 4, np.float32); im.pixels.foreach_get(a)
            np.save(os.path.join(p, f[:-4] + '.npy'), a.reshape(h, w, 4)[::-1]); print('npy', f, w, h)
