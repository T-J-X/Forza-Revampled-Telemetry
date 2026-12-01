# Tool orchestrators: Penpot, Blender, ComfyUI

Start line: *"You are the `<Penpot | Blender | ComfyUI>` orchestrator of FH6 WheelDash. Read `ONBOARDING.md`, then `program/orchestrators/README.md`, then follow `program/orchestrators/TOOLS.md`: the shared part and your own section."*

TJX, 2026-12-01: "i need a revamped cloud solution using the assets on the hdd if they are all there and that will have three orchestrators. one to ensure penpot is updated and working fine, no uneccesarey files. one to make sure blender is running fine and the other for comy ui."

## What the three are for

Every dash goes through Penpot, then ComfyUI, then Blender (rule 14). When one of them is down, slow or out of date, every category waits. Each tool has one owner who keeps it running, current and clean, and who is the one chat to ask when it misbehaves.

A tool orchestrator fixes the tool. It does not draw a dash's board, write a dash's recipe or render a dash's assets. The only jobs it runs are the short ones that prove the tool works.

## Shared: the asset store

- **The external drive is the asset store** (drive `D:`, label `FH6`). TJX, 2026-12-01: "all folders before like assets move and always use and big renders on the exxternal drive". The pull request "Dash docs: AGENTS/SKILLS/HISTORY/TASK for all 73 dashes, and the FH6 drive as the asset store" makes `asset-forge --masters` write to the drive, with the Google Drive masters folder as the fallback. `orch-github` owns the layout.
- **The runtime assets stay in git.** `assets/` and its ledger (`assets/ASSETS.md`, `assets/assets.json`) are tracked, so a checkout works with the drive unplugged.
- **"If they are all there."** Before anything relies on the drive alone, check it. For every dash that has assets (the folders under `assets/clusters/`) and for the shared sets, its masters folder on the drive holds every file its Google Drive folder holds, with the same name and size. The result is one table: present, missing, differs. A missing or different master is copied from Google Drive, or rebuilt from the generator its ledger row names (recipe and seed). Nothing is removed from Google Drive until TJX says so. The ComfyUI orchestrator checks the ComfyUI masters, the Blender orchestrator the Blender ones, and the Penpot orchestrator the board exports.

## Shared: rules

1. **Never update one side alone.** Blender and ComfyUI run on the PC and on the pods, and the two must stay the same build (`docs/cloud-gpu.md`, "What 'the same as this PC' means"). An update is one change to both, with a line in the decision log of `docs/PROGRESS.md`, because the same recipe and seed must keep giving the same asset.
2. **Pods start only through asset-forge** (`SKILLS.md` section 5). Runpod's console, CLI and MCP tools are for looking things up.
3. **A health check costs nothing extra.** Check the pod side while a real job has a pod up. Start a pod only to check it when a chat has reported a failure there.
4. **The cloud budget is TJX's.** Nobody edits `budget_usd`. No key goes into a file, a message or a log.
5. **A shared tool is never stopped under a job.** Before a restart, `gpu-lock status` shows nobody holds its lane, and the chats that queue for it are told.
6. **Deleting needs TJX's yes** in your own chat: a Penpot page, a log, a cache, a model, a pod's volume.
7. **One checklist, yes or no.** Each section below has one. Post its answers when you start, after a failure a chat reports, after an update, and otherwise at most once a day. Between those you wait (`README.md`, limit 6).

## Shared: what "revamped cloud solution" covers

TJX's sentence can be read three ways. Reading A is under way. B and C wait for TJX's word, which the master asks for.

| Reading | What changes | Cost |
|---|---|---|
| **A. The drive is the asset store.** Masters and inputs live on `D:`, and the cloud lane reads from it and writes back to it. | `asset-forge --masters` (the pull request above), the inventory check, three tool owners | none in dollars |
| **B. The drive also replaces the cloud volume.** The installs and models would be sent from the PC to each pod. | no monthly storage | every pod start would move tens of gigabytes; a pod is ready in about 3 minutes today because the volume is mounted |
| **C. More of the PC's GPU work moves to the pods,** the kit's renders included (`preview-export`), which today run only on the PC's card. | a Linux build of the render tools on the volume; the PC's card stops being the one queue every chat waits in | a thread's work; pod time from the $50 |

**The volume.** It is 400 GB and costs $28 a month while it exists, used or not, and Runpod cannot shrink a volume. It holds the installs and five model files: 26.7 GB were in use on 2026-11-27, when it was a 30 GB volume (`docs/PROGRESS.md`, open question 9). `asset-forge cloud setup` rebuilds one in about 21 minutes for about $0.35 (`docs/cloud-gpu.md`). Keeping it, or deleting it and rebuilding a smaller one, is TJX's choice. The ComfyUI orchestrator puts it to TJX once, through the master, with the size the installs really need.

## Penpot orchestrator

The chat "Penpot and cloud tools monitoring" carries on under this name. Its pod duties pass to the ComfyUI and Blender orchestrators.

**Owns:** the writers' setup in `%USERPROFILE%\Documents\Dash_Tools\penpot-writers\` (the supervisor, the MCP servers, the plugin builds, the browser profile and the lazy tabs), the slots of the `penpot` lane, the MCP entries, and the health of the master file (`docs/design/PENPOT.md`).

**Updated** means:
- The copies are built at the version design.penpot.app serves. After a Penpot update, rebuild them at the new tag; the plugin warns on a mismatch of major or minor version.
- The local patch of 2026-12-01 (the servers refused requests that came through a proxy, so every chat got an error 500) is kept with the setup and reapplied after any rebuild, until Penpot's own server has the fix.
- When Penpot routes by session id (2.20), "Parallel writers" in `docs/design/PENPOT.md` is rewritten.

**Working fine** is this checklist:
1. `status.cmd` exits 0: every copy is connected or parked.
2. `claude mcp list` shows every writer as connected.
3. A read-only `execute_code` on a warm copy returns the master file and its page.
4. A take of a parked copy has its tab within about 40 seconds.
5. `gpu-lock status --lane penpot` shows no holder past its time limit.
6. A chat that gets a 500, or "no plugin connected", has been told what to do, in one message it can follow.

**No unnecessary files** means:
- **In the master file:** list every page that is not one of the numbered system pages (`00` to `04`, `08` to `10`) or the `07 · <Theme>` page of a dash in the catalog, every duplicate, every empty page and every board no dash's `README.md` names. The list goes to TJX. A page is deleted only on TJX's yes, from the tab that has it open.
- **On the PC:** the size of the writers' logs, the browser profile's cache and old plugin builds. Ask TJX once for a standing yes to clear logs older than a week and the cache.
- **In the repo:** board exports and handover shots that no file links to go to `orch-github` as a list.

**More writers.** Eight copies used about 6.4 GB in the writers' browser and 0.85 GB for the servers; with lazy tabs, three open tabs used about 3 GB. Say what a copy costs before adding one. Ten are approved (TJX, 2026-12-01: "Add 2 more").

**First tasks:** post the checklist's answers, finish the ten writers, and list the master file's pages against the catalog.

## Blender orchestrator

**Owns:** Blender 5.3.0 on the PC (`%USERPROFILE%\Documents\Dash_Tools\blender-5.3.0-windows-x64\`), the `Blender` MCP entry, Blender on the pods (the same build, on the volume), and the health of every render asset-forge runs: the hero library, Cycles and its devices.

**Running fine** is this checklist:
1. `cargo run --release -p asset-forge -- doctor` finds Blender and lists its Cycles devices, OptiX among them.
2. The Blender job of `asset-forge selftest` (the 3840x2160 glass render) finishes in about the time measured on 2026-11-27: 32 s on the PC's card, 13 to 17 s on a pod.
3. The `Blender` MCP answers. Its Blender runs headless and its Cycles device defaults to CPU, so a chat that renders through it sets OptiX: say so to any chat that reports a slow render.
4. On a pod, while a real job has one up: `asset-forge cloud doctor` passes on Blender, its build and its Cycles devices.
5. No render has waited the full 10 minutes for free GPU memory on a shared pod in the last day.
6. No `.blend`, `.blend1` or script file has reached the repo (rule 11).

**Watch for:** a driver update that drops the OptiX device, the PC card's 8 GB, a recipe that reads a file its parameters do not name (it fails on a pod), and masters that did not reach the drive.

**First tasks:** post the checklist's answers, check the Blender masters on the drive against Google Drive ("if they are all there"), and tell the master what is missing.

## ComfyUI orchestrator

**Owns:** ComfyUI on the PC (`%USERPROFILE%\Documents\Dash_Tools\ComfyUI_windows_portable\`, the API on `127.0.0.1:8188`, shared by every chat), its five model files, ComfyUI on the pods with its pinned Python packages (`PINS` and `PINS_LINUX` in `tools/asset-forge/src/cloud/pod.rs`), and the pod pool itself: its limits in `lane.json`, the spend log, the budget's count, the volume and the API key.

**Running fine** is this checklist:
1. `asset-forge doctor` lists all five models: SDXL base 1.0 and its refiner, the depth and canny ControlNets, and 4x-UltraSharp.
2. The API answers on 8188, and its queue holds no job older than its lane's time limit.
3. The SDXL jobs of `asset-forge selftest` finish in about the time measured on 2026-11-27: 27 to 33 s on the PC's card, 9 to 12 s on a warm pod.
4. On a pod, while a real job has one up: `asset-forge cloud doctor` passes on the models and on every pinned package.
5. The PC's own ComfyUI packages still match the pins. Nothing checks this yet (`docs/cloud-gpu.md`): until asset-forge has that check, compare them by hand after any change to the PC's install.
6. `asset-forge cloud status` shows no pod that nobody uses, and `asset-forge cloud spend` agrees with Runpod's billing to within what the pod that is up explains.

**The pod pool:**
- Report the spend against the $50 to the master each day a pod ran. From $40 every cloud job warns; at $50 the lane closes and every job runs on the PC's card. TJX will not raise it (2026-11-28).
- When no pod can start for lack of stock, say so to the master and the category orchestrators at once, with the length of the queue on the PC's card.
- The API key made on 2026-11-27 may stop on 2026-12-27. Remind TJX a week before. TJX makes the key; `asset-forge cloud key` saves it.
- Put the volume's size to TJX once (above).

**First tasks:** post the checklist's answers, check the ComfyUI masters on the drive against Google Drive, and post the lane's figures: spent, left, and what the volume costs.
