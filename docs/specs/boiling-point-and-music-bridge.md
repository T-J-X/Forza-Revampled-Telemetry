# Boiling Point dash and the music bridge: design (2026-12-09)

Two projects, decided together in the Orchestrator · Abstract chat on 2026-12-09:

1. **The music bridge:** the overlay plays the part of a Forza radio station for whatever music app TJX runs (Plexamp, Apple Music and the like). It reads that app's sound and track, shows a now-playing card, and lets him control the music from the game.
2. **Boiling Point:** a new Abstract dash, a lava lamp that boils. It reacts to the music, to the engine, or to both.

The dash depends on the bridge's audio features, and the bridge stands on its own (the card and the controls work with every dash).

## Intent: TJX's words

All quoted from the Orchestrator · Abstract chat, 2026-12-09.

- "like the very liquid dash, i would like to add one now similar, the difference is that it reacts to the music i will play through plex amp"
- "Make a bridge maybe for a radio station for Plex amp or another provider like Apple Music to be active as a station in Forza"
- On option B (the overlay station), he asked "And I can still hear engine sounds etc ?". The answer was yes: Forza's radio is off, and every other game sound stays.
- "it would also be cool to have two variants one with music reaction and one with in game engine reaction. But one with both but in game music control would be dope"
- "Yes for Apple Music or Plex amp etc in game control and a card if the album / song artwork , name and song name would be cool"
- "now playing card could show like it would in Forza but radio would be off". On the card as played back to him: "Perfect"
- On the look: "What about also steam, very dynamic with geometric maths compex yes but fluid joining of bubbles like a Lava lamp, beat drops evident"
- On the Boiling Point concept as played back: "Yes. Make it work"

The why: he drives with his own music on, and wants the dash and the overlay to make that music feel like part of the game, the way Forza's own radio does.

## Goals

- **One dash with three reaction modes** (setting `Music`, `Engine`, `Both`):
  - Music: it moves to the music app's sound only.
  - Engine: it moves to the car's telemetry.
  - Both: the music sets the rhythm and colour, and the engine adds heat.
- **A now-playing card**, laid out like Forza's own radio pop-up: album artwork, station line, song title, artist. It shows on every track change.
- **Music control in the game:**
  - an OSD Music tab;
  - a button combo while driving for skip and pause, which never uses A, B, X or Y.
- **Ducking:** the music fades down when the dash hides (pause, menus, Forza in the background) and fades back when he drives again.
- **Any app that reports to Windows' media controls** works: Plexamp, Apple Music, Spotify and others. Nothing is specific to one provider.

## Non-goals (this round)

- **A real station inside Forza's radio** (option A below). That needs game-folder writes or hooking the game's audio, each install needs TJX's GO (rule 8), and it may break on every game patch. If wanted, it is a later, separate project.
- Spotify Connect, a Plex server API client, lyrics, and a playlist browser in the OSD.

## Anti-goals: these make it a failure even if it works

- Anything that writes into the game folder or touches the game's process.
- The music drowning out the instruments: gear and speed must read first at all times (rank order gear > shift > speed > tach).
- Strobing on beats: music moves shape and volume, never flashes light (WCAG 2.3.1, the `driver-glance-and-motion-audit` flash lines). This holds at any tempo.
- Engine or game sound leaking into the music reaction (the dash must not "dance" to the V8 in Music mode).
- A music button that also fires a Forza action TJX relies on, or any use of A, B, X or Y (`MASK_MANUAL_LOCK`).
- Track names, artist names or artwork written to a log, a file or the network.

## Approaches considered

### For the bridge

| | What it is | Trade-off | |
|---|---|---|---|
| A. A real station in Forza | Like the community "Spotify Radio" mod by BigJohn0, which replaces FH6's Streamer Mode station via Spotify Connect (closed source, installs into the game folder) | The game's own mix, volume and ducking. But we must reverse-engineer the game's audio, it writes into the game folder, it breaks on patches, and the online-ban risk is unknown | not chosen |
| **B. An overlay station** | Forza's radio is off; the overlay reads the music app through Windows, draws the card, gives the controls and the ducking, and feeds the dash | The game folder is untouched and it fits every repo rule. The music is outside the game's mix (the fade covers the pauses) | **chosen**: TJX built on it ("now playing card could show like it would in Forza but radio would be off") |
| C. Use the existing Spotify mod | Works today | Spotify Premium only; no Plexamp or Apple Music | not chosen |

### For the variants

- **Chosen:** one dash with a three-way reaction setting. He can flip it mid-drive, and it is one design to keep at the bar.
- **Not chosen:** three catalog dashes. That would make three near-copies, against "keep dashes apart".

### For the dash's look

Five ideas were presented: bass breath, album light, beat splash, liquid equaliser and tide. TJX answered with his own direction (steam, geometric maths, lava-lamp bubbles, evident beat drops). Boiling Point combines his direction with two of the five: album light, and bass as heat.

## Part 1: the music bridge

### Sources

- **Track and control: Windows' system media controls** (`Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager`), read in `fh6-win`.
  - What it gives: the current session's app id, title, artist, album, artwork thumbnail, playback state and timeline.
  - What it does: play, pause, next and previous.
  - Plexamp reports here only in recent versions. 4.50.8 had a bug that showed "tv.plex.plexamp" with no title or art, so the bridge must cope with a session that has controls but empty text: the card is then skipped and the controls still work.
- **Sound for the reaction: process loopback.** WASAPI capture of the music app's process tree only (`ActivateAudioInterfaceAsync` with `AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK`, include the target process tree), so the game's sound never enters it. The PC runs Windows 11.
  - **Map the media session to a process.** The session's app id identifies the app; the builder maps it to its process tree, and a config field naming the exe (`Plexamp.exe`, `AppleMusic.exe`) is the fallback.
  - **Fallback for an older Windows:** if process loopback is not available, capture the default output device. The OSD then says that game sound mixes in, and Music mode is marked as degraded.
- **Volume for the fade:** the music app's own audio session volume (WASAPI session `ISimpleAudioVolume`), never the Windows master volume.

### Analysis (pure Rust, `fh6-core::music`)

The analysis runs on the capture thread, never on the render thread. It publishes a small `Copy` struct, `MusicFeatures`, lock-free (`ArcSwap`, like telemetry):

| Field | Meaning |
|---|---|
| `level` | loudness envelope 0..1 (fast attack, slow release) |
| `bass`, `mid`, `treble` | band energies 0..1, normalised against a running window so quiet and loud masters both move the dash |
| `kick` | onset pulse 0..1 on the bass band (spectral flux), decaying |
| `hat` | onset pulse on the treble band |
| `tempo_bpm`, `beat_phase` | estimated tempo and phase, when confident; otherwise zero confidence |
| `build` | build-up intensity 0..1 (bass thinned, mid and high energy rising for several seconds) |
| `drop` | drop event pulse 0..1: after a build, the bass returns hard; or, for songs with no build, a chorus surge (loudness jump against an 8 s mean) |
| `playing`, `confidence` | whether music is present, and how much to trust the beat fields |

- The FFT is the pure-Rust `rustfft` crate. Add it with a line in the `docs/PROGRESS.md` decision log (rule 6).
- **Latency:** capture buffer plus analysis under about 40 ms. The render thread reads the latest features on its next frame, with no queue.
- **Without music** (bridge off, nothing playing, or capture failed): `MusicFeatures::SILENT`. Every consumer must treat that as normal.

### Into the clusters

- **New field:** `FrameInput` gets `music: &MusicFeatures` (`fh6-kit::cluster`). Every existing dash ignores it.
- **Tests and previews never use live audio:** `preview-export`, `dash_gates` and the goldens feed scripted features, so renders stay deterministic.
  - Add a scripted music source, a small synthetic feature timeline: a 120 BPM click, a 16-bar build and a drop.
  - Add `--music-script`, mirroring `--pad-script`.

### The now-playing card

- **Look:** matches FH6's own radio pop-up: position, size, slide-in, hold time and slide-out.
  - **The reference (orchestrator's call):** stills and frame-stepped timing come first from public FH6 gameplay footage of a radio song change, at 4K where available. If those don't settle position, size or timing, ask TJX for one short capture with the radio briefly on (`tools/screen-capture` for stills, a frame-stepped recording for timing).
  - The references sit in the dash's `research/` folder on D: and are never shipped. Nothing is copied from the game's files.
  - The Penpot board for the card waits on this reference.
- **Content:**
  ```
  ┌────────┐   PLEXAMP            ← station line: the app's name, or TJX's own station name
  │ album  │   Song title
  │  art   │   Artist
  └────────┘
  ```
- **When it shows:** on every track change, and briefly on a combo skip or pause.
- **Where it may sit:** never over the gear and speed envelope. It obeys the visibility rule (rule 9: hidden when the dash is hidden).
- **Artwork:** decoded off the render thread and uploaded in steps, as `CarLogo`'s `DialLoader` does. No per-frame allocation.
- **Drawn by the kit.** The design follows the board-first rule (a Penpot board before code).

### Ducking

Orchestrator's call (2026-12-09), for TJX to check.

**When it ducks:** only while Forza is running and in front, and not racing (`IsRaceOn == 0`: the pause menu, the map, menus). Then the bridge fades the music app's session volume to `duck_level` (default 15 %) over 400 ms, and restores it over 800 ms when racing resumes.

**When it does not duck:**
- **The OSD is open.** That is where he controls the music. The live view's Boiling Point reacts to the music at full level.
- **Forza is in the background**, for example while he picks a song in Plexamp.
- **Forza is not running.** His music at the desktop is never touched.

**Option:** pause instead of fade (`music_duck_mode`).

**Hand changes:** never fight a volume he changed by hand during a duck. On restore, the bridge keeps his new value.

**Analysis while ducked:** the analysis normalises its bands over a running window, so a ducked signal still reads. Nothing is drawn while ducked anyway: the dash is hidden by rule 9, except in the OSD live view, which does not duck.

### Controls

- **OSD Music tab:**
  - play/pause, next, previous;
  - source (auto, or a named app), station name;
  - reaction mode (for Boiling Point), duck level and mode;
  - card on/off.
  - The OSD is owned by orch-osd, and `docs/design/OSD.md` lists new tabs as a non-goal. The bridge's builder asks orch-osd for a sixth tab, quoting TJX's words above.
  - **If orch-osd declines (orchestrator's call):** the same controls go in as a "Music" section at the end of an existing tab, the one orch-osd names. Nothing else changes.
- **While driving:** next, previous and play/pause on a chord, remappable through the existing remapper.
  - **Remapper limits:** the remapper ignores the D-pad and refuses LB or RB alone, so the chords are built from Menu, View, L3/R3, LB/RB and Guide.
  - **Defaults:** the overlay cannot swallow a press, so Forza sees it too. The builder picks the defaults only after checking FH6's controller bindings, so that they fire no Forza action TJX uses.
  - **Collisions:** they must not collide with the OSD's View hold or the RB camera ring.
  - **Manual lock:** no A, B, X or Y; `0xF000` is stripped on input and in every saved mask.

### Config

New `AppConfig` fields, versioned with a migration and dropped-with-a-warning when bad:

- `music_bridge_enabled`
- `music_source`
- `music_station_name`
- `music_card_enabled`
- `music_duck_mode`, `music_duck_level`
- `music_combo_next`, `music_combo_prev`, `music_combo_play`
- `boiling_point_reaction` (`Music` | `Engine` | `Both`, default `Both`)

### Where the code goes

- **`fh6-win`:**
  - `media` (system media controls, session volume);
  - `audio_capture` (process loopback, capture thread).
  - `unsafe` stays here, with `// SAFETY:` comments.
  - It needs the `windows` crate features for `Media_Control`, `Win32_Media_Audio` and the activation interfaces.
- **`fh6-core::music`:** the features struct, the analysis and the detectors. Pure Rust, no Windows, unit-tested on synthetic signals.
- **`fh6-app`:**
  - thread wiring;
  - the card;
  - the duck;
  - the combo.
- **`fh6-osd`:** the Music tab.

## Part 2: the Boiling Point dash

- **Catalog:** Abstract (section 9), the 75th row (TwinDialCharm took row 74 on 2026-12-09), family `FluidGenerative`, `Target::Concept`.
  - The catalog, `CATALOG.md`, `AGENTS.md`, `ONBOARDING.md` and the tests say 74 dashes and 9 in Abstract. They change to 75 and 10, following the row-74 file list of commit ce6ec0cc.
  - Snake name `boiling_point`; display name "Boiling Point" (working name; TJX may rename it).
- **It must differ from its neighbours:**
  - KineticLiquidMetal (chrome metaballs);
  - AeroSmokeTunnel (smoke streaklines);
  - FaradayMandala (Faraday standing waves on liquid metal);
  - LiquidMorph (sapphire drops);
  - CymaticResonanceField (cymatics).
  - This dash is translucent glowing wax and billowing steam, with convection geometry. It shares no skeleton with them.

### The look, as TJX approved it

```
      ~ ~  steam wisps  ~ ~
   (  )    ( wax )   (   )
      (  )  ┌─────┐ (  )
   (    )   │  4  │   (  )      ← still clear glass lens: gear + speed
            │ 142 │
   ═════════╧═════╧══════════   ← heating coil = rev ribbon
```

- **At rest:** glowing wax bubbles drift up and sink slowly through OLED black, joining and pinching apart like a lava lamp (smooth union of implicit blobs).
  - They are lit from inside, with colour from the album artwork in Music and Both modes, and from the car's palette in Engine mode.
  - On a track change the new colours pour in from one side.
- **Heat:** bass in Music mode, revs and throttle in Engine mode. More heat makes the bubbles rise faster and merge more.
- **The build-up:** as `build` rises, the blobs organise into a honeycomb of Rayleigh–Bénard convection cells.
  - The cell size tightens with the build, and faint rising sheets mark the cell walls.
  - The geometry grows out of the fluid: an order parameter 0..1 blends free drift into the lattice.
- **The drop:** everything fuses into one mass and boils over into a burst of steam that billows out, then condenses back into bubbles over a few seconds.
  - It is evident, but it moves rather than flashes: the brightness change is capped and its rise time kept slow, so WCAG 2.3.1 passes at any tempo.
  - `reduced_flash` softens it further.
- **Treble:** hi-hats send fine steam wisps off the bubble tops.
  - The steam stays dim, so the static cap holds and the glance gate holds.
- **The instruments:**
  - **Gear and speed** sit in a still, clear glass lens at the centre (the kit's `OpticalGlass`). Nothing moves them. Gear contrast is 7:1 and speed 4.5:1 at the 960x540 glance whatever passes behind them; the lens may need a dark backing to hold that.
  - **The rev ribbon** is the lamp's heating coil along the bottom. Its shift point is right for every car (R7, `REV-LIMITER-SPEC.md`).
  - **The limiter** boils the liquid locally at the coil in the shift colour, which is clearly different from a beat drop (whole-body boil).
- **The modes:**

| | Heat | Rhythm | Colour | Big event |
|---|---|---|---|---|
| Music | bass | kicks, hats | album art | the drop |
| Engine | revs, throttle | gear changes, boost | car palette | the limiter |
| Both | bass + revs | music | album art | limiter (always wins), then drop |

- **When the music stops** (`playing == false`), Music mode behaves as Engine mode until music returns, so the dash is never dead.
- **The standard 4 states per view**, cockpit and hood, as every catalog dash has. Every dash rule applies:
  - per-frame allocation free;
  - dash CPU under 0.3 ms;
  - GPU under 0.5 ms at 4K;
  - parked or dimmed GPU at or under 0.5 ms;
  - static cap 0.20;
  - premultiplied edges;
  - the brand logo zone;
  - the OSD carousel.
- **The pipeline is the normal one** (rule 14, `CLUSTER_PROMPT.md`):
  - research;
  - the 5-golden check and the reuse gate;
  - Penpot board `07 · BoilingPoint` (R0);
  - ComfyUI (wax and steam reference plates);
  - Blender (the lamp's glass and the coil, if hardware is used);
  - the kit;
  - the gate (R1–R12);
  - the six-lead panel with hat 3C;
  - merge by rule 16.
  - The steam uses the kit's GPU fluid and noise; the bubbles are the dash's own implicit-surface code, or a new kit primitive added properly (the kit has no metaball primitive today).

## Who builds it (orchestrator's call)

Both projects sit in section `9 · Abstract`, because TJX asked for them in that chat. There are two build chats, each on its own branch and pull request, each merging itself by rule 16.

- **`Build MusicBridge`** owns the bridge across crates:
  - `fh6-win` `media` and `audio_capture`;
  - `fh6-core::music`;
  - the `FrameInput.music` field in `fh6-kit` (every dash gets the silent default; `dash_gates` proves nothing else changes);
  - the scripted music source;
  - the card, the duck and the chords in `fh6-app`;
  - the Music controls in `fh6-osd` (after orch-osd agrees, see Controls).
  - It merges its interface (the struct, the field, the scripted source) first, as its own small pull request, so the dash builds against `main`.
- **`Build BoilingPoint dash`** owns:
  - the dash;
  - its catalog row;
  - the 74 → 75 and 9 → 10 count changes (`catalog.rs`, `CATALOG.md`, `AGENTS.md`, `ONBOARDING.md`, the tests).
  - It runs the normal dash pipeline, and Orchestrator · Abstract gates it and runs its panel.

## Order of work

1. **The bridge's interface first:**
   - `MusicFeatures` with its silent default;
   - the `FrameInput` field;
   - the scripted music source.
   - Then the dash can be designed and built against scripted music while the capture is written.
2. **In parallel:**
   - (a) the bridge: capture, analysis, system media controls, card, duck, combo, OSD tab;
   - (b) Boiling Point: research and the Penpot board.
3. **Boiling Point's build**, then its gate and panel. It merges after the bridge, or with the bridge's interface alone, with Music mode falling back to Engine until the capture lands.

## Left to the builder

- FFT size, hop, band edges, the onset, tempo and drop detector constants (tune on real tracks across genres).
- Mapping a media session to its process, and the fallback order.
- The default driving combo (after checking FH6's bindings).
- How the blobs are drawn: analytic smooth union in the dash, or a kit primitive.
- The steam method within the kit's fluid and particles.
- The card's exact measurements, from the FH6 reference.

## Rules that bind this work

- Rule 4: no A, B, X or Y.
- Rule 6: hygiene; a dependency gets a decision-log line.
- Rule 7: the frame budget; audio work stays off the render thread.
- Rule 8: nothing in the game folder.
- Rule 9: visibility.
- Rule 11: Rust only.
- Rules 12 and 16: reviews and merge.
- Penpot first (board before code, even small moves).
- TJX's "best of the best" hardware bar for any physical part.
