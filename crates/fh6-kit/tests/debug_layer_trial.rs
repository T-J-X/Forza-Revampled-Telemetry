//! A trial, not for main: devices that come and go beside each other, as in a test program.
#![cfg(windows)]

use fh6_gpu::GpuContext;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

fn number(name: &str, default: u64) -> u64 {
    std::env::var(name).ok().and_then(|s| s.parse().ok()).unwrap_or(default)
}

#[test]
fn devices_come_and_go() {
    let end = Instant::now() + Duration::from_secs(number("TRIAL_SECONDS", 2));
    let made = AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..number("TRIAL_THREADS", 4) {
            s.spawn(|| {
                while Instant::now() < end {
                    let ctx = GpuContext::headless().expect("a DX12 adapter or WARP");
                    let samplers: Vec<_> = (1..8)
                        .map(|i| {
                            ctx.device.create_sampler(&wgpu::SamplerDescriptor {
                                lod_max_clamp: i as f32,
                                ..Default::default()
                            })
                        })
                        .collect();
                    drop(samplers);
                    made.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    println!("devices: {}", made.load(Ordering::Relaxed));
}
