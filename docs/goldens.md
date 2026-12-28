# Image goldens: lavapipe, on GitHub or in WSL on the PC

The image goldens (`tests/golden/images/*.png`, checked by `cargo test -p fh6-clusters --test golden_images`) are written and checked on one renderer only: Mesa's software Vulkan driver, lavapipe. Two places have it, and they draw the same bytes:

- **GitHub**, with the workflow `goldens` (`.github/workflows/goldens.yml`): the first choice since 2026-12-22. It takes no build lane and no memory of the PC.
- **WSL Ubuntu on the PC**: the second way, when GitHub cannot be reached or its queue is long.

How it came to this:

- TJX, 2026-11-29: "Cloud lavapipe only": no golden is written on the RTX card, which differs from lavapipe by one level on near-black steps (0.5 to 0.8% of pixels).
- TJX, 2026-11-30, choosing "WSL lavapipe here" when no cloud session could start from the PC. This page then said that another machine's lavapipe may not draw the same pixels.
- Measured on 2026-12-22: it does. All 392 pictures have the same SHA256 from WSL on the PC (i9-12900H) and from GitHub (AMD EPYC 9V45), and a GitHub machine with an Intel Xeon 8370C named the same files. On the same day TJX asked the Project Lead to "just sort out a perfect pipeline so we can get as much done as proper full blast", and said yes to the goldens on GitHub (11:36 UTC).
- Proved the same day, in both directions, before it counted: one review value moved by 0.01 g turned the run red, and it named the 18 pictures that moved (run 51056491791); the same change with those 18 pictures committed was green (run 51058653253).
- The reference, in both places: Mesa 26.0.8-1ubuntu0.3, `llvmpipe (LLVM 21.1.8, 256 bits)`, rustc 1.100.0. llvmpipe compiles its shaders for the processor it finds, so the workflow sets `LP_NATIVE_VECTOR_WIDTH=256`: GitHub's machines have AVX-512, the PC has not. If Mesa is upgraded, both places change and every golden is drawn again in the same commit.

`golden_images` enforces this (`crates/fh6-clusters/tests/support/mod.rs`, `GoldenMode`): it compares or writes only on llvmpipe through wgpu's Vulkan backend as a CPU device. On any other adapter (the card, WARP) it still renders every cluster, so a wgpu error or a panic fails, but compares nothing and prints one line saying so; `FH6_UPDATE_GOLDEN` fails there rather than overwrite a golden with a card render. `FH6_GOLDEN_STRICT=1` compares or writes on any adapter, for a deliberate experiment only.

## Compare one dashboard in an isolated Linux build

Use the [reference workflow](../.github/workflows/goldens.yml) for the Vulkan build and the exact driver above. Keep any backend changes in a disposable copy. [The test helper](../crates/fh6-clusters/tests/support/mod.rs) locates `tests/golden/images` relative to the **compiled** cluster manifest. Changing directory cannot redirect the binary. Use a private copy of the references at that root, with no links back to the checkout. Record their hashes before and after the check.

With the reference environment active, set `golden_binary` to the `golden_images` test executable from that build. Replace the example with the [exact test name](../crates/fh6-clusters/tests/golden_images.rs).

```sh
unset FH6_UPDATE_GOLDEN FH6_GOLDEN_STRICT
export LP_NATIVE_VECTOR_WIDTH=256
"$golden_binary" --exact gt7_hood_pro --list
"$golden_binary" --exact gt7_hood_pro --nocapture --test-threads=1
```

- **Unset both switches.** Even `FH6_UPDATE_GOLDEN=0` requests a write. Strict mode can force a comparison on a different adapter.
- Require one selected dashboard, the log line `image goldens: Check on llvmpipe` with the reference Vulkan CPU driver, and the test result. A render-only run or zero selected tests gives no comparison evidence.
- Start with a clean output directory containing the tracked references. A difference attempts to write `.actual.png` and a pass attempts to remove any old actual. A missing or unreadable reference returns before either operation. Record every expected view, state and applicable race page from the test, including missing or unreadable references. File counts alone cannot establish a pass. Keep [visual review](DESIGN_BAR.md) separate.

## On GitHub

From your worktree in Git Bash, on a pushed head that holds `origin/main` (in the background, about 15 minutes, most of it drawing):

```
bash ~/Documents/Dash_Tools/bin/gh-check.sh --goldens --pictures <an empty folder>
```

It asks for the run (`gh workflow run goldens.yml --ref <branch>`), waits and prints the verdict. The run does three things on one machine:

1. **Twice:** your branch draws every picture two times: each dash alone in a program of its own, then after other dashes (four programs, each with every fourth dash). The bytes must be the same.
2. **Check:** where git holds other bytes for a picture, the test compares the two within its own tolerance.
3. **Main:** `main`'s code is built in the same place and draws them too. A picture whose bytes your branch changes must be in git with exactly the new bytes. So a change in shared code can no longer move another dash's picture unnoticed.

| Verdict | What to do |
|---|---|
| `GOLDENS GREEN <sha>` | on exactly your head it replaces both golden runs of rule 16 |
| `not-in-git`, your own dash | the new pictures are in your folder: open every one and check it like a render (`fh6-visual-review`), copy them to `tests/golden/images/`, commit them by explicit path, push, ask again |
| `not-in-git`, another dash | your shared code changes that dash: take the change back, or show it to its chat first |
| `unstable` | the picture depends on something that is not the state (time, a random seed, what was drawn before it): fix that |
| `gone` | a golden in git that nothing draws any more: delete it with the code that drew it |
| "older than main's own code" | an old drift within the tolerance, not yours: leave it alone |

## The motion frames, on GitHub

The goldens are still pictures. Shared code can leave all of them alone and still change how a dash moves. The workflow `frames` (`.github/workflows/frames.yml`, since 2026-12-22) draws every motion frame with `main`'s code and with yours and compares the bytes. It uses the driver above, so it needs neither the card nor a lane.

From your worktree in Git Bash, on a pushed head that holds `origin/main` (in the background, 20 to 30 minutes):

```
bash ~/Documents/Dash_Tools/bin/gh-check.sh --frames --pictures <an empty folder>
```

- **Drawn:** every dash that is built on both sides, taken from the registry, as `preview-export` draws it: all states of both views, `sequence/`, `held_sequence/` and the `--revs-motion` runs, each with the three limiter styles. One placeholder stands for all dashes that are not built yet.
- **Not drawn:** Face light Dim and Dark, other cars and logo zones, the OSD, and the times on the graphics card. Show those yourself when your change touches them.
- Each dash and limiter style has a process of its own, on both sides. `preview-export` keeps one glyph atlas for everything it draws, so in one process a new font in one dash would change the bytes of every dash drawn after it. (The golden test empties the atlas before each dash.)

| Verdict | What to do |
|---|---|
| `FRAMES SAME <sha>` | nothing moves differently. On your head this is the proof that a branch with shared code owes the other dashes |
| `FRAMES CHANGED <sha>`, green | only dashes whose own folder you change differ: look at the pairs in your folder and say in the handover what changed |
| `this branch moves another dash`, red | your shared code changes the dashes it names: take the change back, or show the pairs to their chats first |
| `FRAMES INCOMPLETE <sha>`, red | a dash failed, or drew fewer frames than `main`. The lines below say which and why. If a machine stopped, ask again with `--again` |

The download holds at most 42 of the frames that differ, spread over the dashes, each as `<dash>-<sequence>-<frame>-branch.png` and `-main.png`.

## Review renders without the card

```
bash ~/Documents/Dash_Tools/bin/gh-check.sh --render <Name> <an empty folder>
```

GitHub draws the dash from your pushed head, as `preview-export --cluster <Name>` does, and the folder comes back to you. `--flags "<list>"` adds any of `--stills`, `--revs-motion`, `--no-assets`, `--car-colours`, `--limiter-style breath|steady`, `--face-light dim|dark`, `--logo-zone Brand|Name|Both|TJX` (TJX's own logo without it, the car's with `--car`), `--max-rpm <N>` and `--car <N>`. The page in it shows no GPU times: those are measured on the card.

## In WSL: one-time setup (Ubuntu, as root)

```
apt-get install -y build-essential pkg-config libvulkan1 mesa-vulkan-drivers vulkan-tools
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs -o /tmp/rustup-init.sh
sh /tmp/rustup-init.sh -y --profile minimal --default-toolchain 1.100.0
VK_DRIVER_FILES=/usr/share/vulkan/icd.d/lvp_icd.json vulkaninfo --summary
```

`vulkaninfo` must show `deviceName = llvmpipe (LLVM 21.1.8, 256 bits)` and `driverInfo = Mesa 26.0.8-1ubuntu0.3 (LLVM 21.1.8)`.

## In WSL: the local Vulkan switch (never committed)

The test device is DX12 only, so the WSL build needs two local edits:

- root `Cargo.toml`: add `"vulkan"` to the `wgpu` features;
- `crates/fh6-gpu/src/context.rs`, `new_instance`: `desc.backends = wgpu::Backends::VULKAN;`.

Before committing, undo them (`git checkout -- Cargo.toml Cargo.lock crates/fh6-gpu/src/context.rs`) and stage the golden PNGs by explicit path. A Windows build in the same folder needs them undone too.

## In WSL: writing and checking a dash's goldens

From the worktree root in Git Bash (WSL starts in the same folder), with the build through the gpu-lock `build` lane (lavapipe uses the CPU, not the card):

```
gpu-lock.exe run --lane build --thread "<thread>" --job "lavapipe goldens <snake_name>" -- wsl.exe -u root -e bash -lc 'set -eo pipefail; . ~/.cargo/env; command -v cargo; export VK_DRIVER_FILES=/usr/share/vulkan/icd.d/lvp_icd.json VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json CARGO_TARGET_DIR=/mnt/d/fh6-targets/wsl-<worktree> CARGO_BUILD_JOBS=4; FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters --test golden_images <snake_name> -- --nocapture'
```

- **One dash by its name, or the whole set: the bytes are the same.** The dashes share one kit, so each dash's test first forgets what the others left in it: the letters in the glyph atlas (`Fonts::forget_glyphs`) and the size of the work textures (`Kit::reset_work_size`), both since 2026-12-22. Before that, two typefaces added to one dash changed 14 pictures of five others, the atlas was so full that ValkyrieLmp1 lost letters, and FaradayMandala drawn alone differed in 4 to 13 pixels from FaradayMandala drawn after another dash. GitHub's run draws both ways every time.

- **Run it as root (`-u root`).** The toolchain is installed for root only (`/root/.cargo/bin`), and since 2026-12-08 WSL's default user is no longer root. Without `-u root`, cargo is not found. A script that then prints SHA-256 lines shows the old PNGs and can still exit 0, so nothing is written or checked (seen on 2026-12-08). `set -eo pipefail` and `command -v cargo` make a missing toolchain fail the job.
- **Proof that it ran:** the log shows cargo `Compiling` or `Finished` lines and the `image goldens:` line below. A SHA-256 list alone proves nothing.
- `git status` then shows the pictures that changed. Commit your own dash's by explicit path; for another dash's, see the table above.
- The first line must read `image goldens: Write on llvmpipe (LLVM 21.1.8, 256 bits) (Vulkan, Cpu, ...)`.
- Open every new PNG and check it like a render (`fh6-visual-review`).
- Then run it twice without `FH6_UPDATE_GOLDEN`: `Check on llvmpipe`, every test passes, and no `tests/golden/images/*.actual.png` is left. For byte identity, write them again and compare the SHA-256 of each PNG with the first write.
- `VK_DRIVER_FILES` pins the driver to lavapipe, so another Vulkan driver installed later cannot be picked.
- The cargo target is `/mnt/d/fh6-targets/wsl-<worktree>`. Since 2026-12-09 `D:\fh6-targets` is a junction to `C:\fh6-targets`, so the files sit on `C:` (fast) and the path stays valid. Never put it on `E:`.
