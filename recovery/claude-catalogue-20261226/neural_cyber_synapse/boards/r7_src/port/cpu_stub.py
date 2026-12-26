_gpu = gpu_cycles
def gpu_cycles(sc, samples=64, denoise=True, bounces=12):
    sc.render.engine = 'CYCLES'; sc.cycles.device = 'CPU'; sc.cycles.samples = samples; sc.cycles.use_denoising = denoise; sc.cycles.denoiser = 'OPENIMAGEDENOISE'
    sc.cycles.max_bounces = bounces; sc.cycles.transmission_bounces = bounces; sc.cycles.glossy_bounces = 8; sc.render.film_transparent = True; sc.render.filter_size = 1.2
    sc.render.threads_mode = 'FIXED'; sc.render.threads = 2
    return 'PREVIEW'
