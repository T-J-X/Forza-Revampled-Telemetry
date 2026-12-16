# Image goldens: lavapipe in WSL on the PC

The image goldens (`tests/golden/images/*.png`, checked by `cargo test -p fh6-clusters --test golden_images`) are written and checked on one renderer only: Mesa's software Vulkan driver, lavapipe, in WSL Ubuntu on the PC.

- TJX, 2026-11-29: "Cloud lavapipe only": no golden is written on the RTX card, which differs from lavapipe by one level on near-black steps (0.5 to 0.8% of pixels).
- TJX, 2026-11-30, choosing "WSL lavapipe here" when no cloud session could start from the PC: the goldens are made with lavapipe in WSL on this PC. A cloud container's lavapipe (another Mesa, LLVM or CPU) may not draw the same pixels, so the goldens are not written or checked there.
- The reference: Ubuntu in WSL 2, Mesa 26.0.8-1ubuntu0.3, `llvmpipe (LLVM 21.1.8, 256 bits)`, Vulkan 1.4.335, on the i9-12900H (AVX2, no AVX-512; llvmpipe compiles its shaders for the host CPU, so the CPU is part of the reference). rustc 1.100.0, as on Windows. If Mesa is upgraded in WSL, every golden is regenerated in the same commit.

`golden_images` enforces this (`crates/fh6-clusters/tests/support/mod.rs`, `GoldenMode`): it compares or writes only on llvmpipe through wgpu's Vulkan backend as a CPU device. On any other adapter (the card, WARP) it still renders every cluster, so a wgpu error or a panic fails, but compares nothing and prints one line saying so; `FH6_UPDATE_GOLDEN` fails there rather than overwrite a golden with a card render. `FH6_GOLDEN_STRICT=1` compares or writes on any adapter, for a deliberate experiment only.

## One-time setup (WSL Ubuntu, as root)

```
apt-get install -y build-essential pkg-config libvulkan1 mesa-vulkan-drivers vulkan-tools
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs -o /tmp/rustup-init.sh
sh /tmp/rustup-init.sh -y --profile minimal --default-toolchain 1.100.0
VK_DRIVER_FILES=/usr/share/vulkan/icd.d/lvp_icd.json vulkaninfo --summary
```

`vulkaninfo` must show `deviceName = llvmpipe (LLVM 21.1.8, 256 bits)` and `driverInfo = Mesa 26.0.8-1ubuntu0.3 (LLVM 21.1.8)`.

## The local Vulkan switch (never committed)

The test device is DX12 only, so the WSL build needs two local edits:

- root `Cargo.toml`: add `"vulkan"` to the `wgpu` features;
- `crates/fh6-gpu/src/context.rs`, `new_instance`: `desc.backends = wgpu::Backends::VULKAN;`.

Before committing, undo them (`git checkout -- Cargo.toml Cargo.lock crates/fh6-gpu/src/context.rs`) and stage the golden PNGs by explicit path. A Windows build in the same folder needs them undone too.

## Writing and checking a dash's goldens

From the worktree root in Git Bash (WSL starts in the same folder), with the build through the gpu-lock `build` lane (lavapipe uses the CPU, not the card):

```
gpu-lock.exe run --lane build --thread "<thread>" --job "lavapipe goldens <snake_name>" -- wsl.exe -u root -e bash -lc 'set -eo pipefail; . ~/.cargo/env; command -v cargo; export VK_DRIVER_FILES=/usr/share/vulkan/icd.d/lvp_icd.json VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json CARGO_TARGET_DIR=/mnt/d/fh6-targets/wsl-<worktree> CARGO_BUILD_JOBS=4; FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters --test golden_images <snake_name> -- --nocapture'
```

- **Run it as root (`-u root`).** The toolchain is installed for root only (`/root/.cargo/bin`), and since 2026-12-08 WSL's default user is no longer root. Without `-u root`, cargo is not found. A script that then prints SHA-256 lines shows the old PNGs and can still exit 0, so nothing is written or checked (seen on 2026-12-08). `set -eo pipefail` and `command -v cargo` make a missing toolchain fail the job.
- **Proof that it ran:** the log shows cargo `Compiling` or `Finished` lines and the `image goldens:` line below. A SHA-256 list alone proves nothing.
- The first line must read `image goldens: Write on llvmpipe (LLVM 21.1.8, 256 bits) (Vulkan, Cpu, ...)`.
- Open every new PNG and check it like a render (`fh6-visual-review`).
- Then run it twice without `FH6_UPDATE_GOLDEN`: `Check on llvmpipe`, every test passes, and no `tests/golden/images/*.actual.png` is left. For byte identity, write them again and compare the SHA-256 of each PNG with the first write.
- `VK_DRIVER_FILES` pins the driver to lavapipe, so another Vulkan driver installed later cannot be picked.
- The cargo target is `/mnt/d/fh6-targets/wsl-<worktree>`. Since 2026-12-09 `D:\fh6-targets` is a junction to `C:\fh6-targets`, so the files sit on `C:` (fast) and the path stays valid. Never put it on `E:`.
