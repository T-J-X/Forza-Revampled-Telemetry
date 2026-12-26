
def to_npy(folder):
    for f in sorted(os.listdir(folder)):
        if not f.endswith('.exr'):
            continue
        im = bpy.data.images.load(os.path.join(folder, f), check_existing=False)
        w, h = im.size
        a = np.empty(w * h * 4, np.float32)
        im.pixels.foreach_get(a)
        np.save(os.path.join(folder, f[:-4] + '.npy'), a.reshape(h, w, 4)[::-1].astype(np.float16))
        bpy.data.images.remove(im)
to_npy(OUT)
