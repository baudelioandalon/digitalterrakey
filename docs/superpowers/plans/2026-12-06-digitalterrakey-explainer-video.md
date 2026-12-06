# DigitalTerraKey 6-Minute 9:16 Explainer Video Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build and render a deterministic, frame-synchronized 6-minute (`360 s`, `10,800` frames at `30 fps`) vertical `9:16` (`1080×1920`) bespoke animated explainer documentary for **DigitalTerraKey** (`DTK`, `ARCHITECT:v1.0.0`) with Mexican Spanish neural voiceover (`es-MX-DaliaNeural`), custom Matrix-oceanic motion graphics for every concept, continuous transitions, and mastered ambient-tech audio + SFX.

**Architecture:** An audio-first programmatic video pipeline inside `video/` built with **Remotion (React + TypeScript + SVG/Canvas)** driven by a single generated timeline (`video/src/timeline.generated.ts`). Python scripts synthesize all 28 narration beats via `edge-tts` (`es-MX-DaliaNeural`), calibrate pacing to hit `360.0 s ± 2.0 s`, generate a procedural oceanic ambient-tech soundtrack + beat-synced SFX mixed via FFmpeg (`sidechaincompress` ducking + `-14 LUFS`), and drive six isolated scene components rendered locally through Chrome + FFmpeg to `video/out/digitalterrakey-explainer-9x16.mp4`.

**Tech Stack:** Node 24, Remotion 4 (`remotion`, `@remotion/cli`, `@remotion/bundler`), React 18, TypeScript 5, Python 3, `uvx edge-tts`, FFmpeg / FFprobe, Google Chrome (local macOS binary).

**Spec:** [2026-12-06-criptokey-explainer-video-design.md](file:///Users/baudelio/Documents/ChatGPT/CRIPTOKEY/docs/superpowers/specs/2026-12-06-criptokey-explainer-video-design.md)

## Global Constraints

- Brand name throughout video, audio, and UI chrome: **DigitalTerraKey** (`DTK`, `digitalterrakey.com`), featuring **`DigitalPulseStream`** and **`EARTH ↔ HEART`** visual motif.
- Resolution & cadence: `1080×1920` (`9:16`), `30 fps`, target duration `360.0 s ± 2.0 s` (`10,740 – 10,860` frames), H.264 `yuv420p` + AAC `48 kHz` stereo.
- Safe zones for vertical platforms: top chrome `y: 110–260`, main stage `y: 270–1400`, right margin `112 px` clear, bottom footer card `y: 1416–1616`, bottom `290 px` (`y: 1630–1920`) kept clear.
- Narrator voice: `es-MX-DaliaNeural` via `edge-tts`, zero silent/corrupt beat clips, loudness normalized to `-14 LUFS` with voice-triggered sidechain ducking on music.
- Rust workspace isolation: do NOT modify `Cargo.toml` or any Rust crate files; keep `video/node_modules/`, `video/out/`, and `video/public/audio/` excluded via `.gitignore`.
- Explicit git staging only (`git add -- <specific-files>`) and clean imperative commit messages with zero AI references.

---

## File Map

- Modify: `.gitignore` — ignore `video/node_modules/`, `video/out/`, `video/public/audio/`.
- Create: `video/package.json`, `video/tsconfig.json`, `video/remotion.config.ts` — Remotion + TypeScript project config using local Google Chrome.
- Create: `video/src/tokens.ts` — Matrix-oceanic color palette, typography scale, and `1080×1920` safe-zone constants.
- Create: `video/script/narration.json` — Complete 6-scene, 28-beat Mexican Spanish script with footer telemetry and SFX cues.
- Create: `video/scripts/generate_audio.py` — Generates 28 `es-MX-DaliaNeural` MP3 clips, measures exact durations with `ffprobe`, calibrates pacing to `360 s`, writes `video/src/timeline.generated.ts`.
- Create: `video/scripts/validate_timeline.py` — Automated verification of `28/28` beats, file integrity, zero overlaps, and `[358.0, 362.0] s` total duration.
- Create: `video/scripts/generate_soundscape.py` — Synthesizes continuous voice track, evolving D-Dorian ambient-tech ocean soundtrack with `1 Hz` pulse, per-beat procedural SFX, and FFmpeg ducked/normalized `video/public/audio/master_audio.wav`.
- Create: `video/src/components/BeatHelpers.ts` — Pure frame/progress helpers (`beatProgress`, `activeBeat`, `mulberry32` deterministic RNG, `easeOutCubic`, `easeInOutCubic`).
- Create: `video/src/components/AbyssBackground.tsx` — Animated oceanic gradient, geodesic sonar grid, caustics, and bioluminescent depth particles.
- Create: `video/src/components/LayerChrome.tsx` — Top safe-zone HUD (layer indicator, `ARCHITECT:v1.0.0`, live `1 Hz` heartbeat pulse LED, scene title).
- Create: `video/src/components/SafeFooterCard.tsx` — Bottom safe-zone translucent glass card displaying active beat formula/metric.
- Create: `video/src/components/SceneTransition.tsx` — Five continuous spatial transitions (`orbital-drop`, `lighthouse-sweep`, `twochar-funnel`, `submarine-dive`, `block-ascent`).
- Create: `video/src/scenes/Scene01Context.tsx` — Animations `1A`–`1D` (PRNG pattern freeze, `EARTH ↔ HEART` anagram, 4-layer tower, 4-discipline orbit convergence).
- Create: `video/src/scenes/Scene02PhysicalLayer.tsx` — Animations `2A`–`2F` (NOAA/USGS buoys, UN/LOCODE lighthouse + AIS docking, HMAC zero-PII shield, FaceCheck birth/heartbeat/Master>age consume + diet chart, `DigitalPulseStream` life-to-flatline fade, Ed25519 player probe).
- Create: `video/src/scenes/Scene03DigitalLayer.tsx` — Animations `3A`–`3E` (GDELT/Wikimedia/RSS tide, Brands Register API portal, 64-char SHA3-256 → 2-char laser extractor shattering 96.87%, Ping `rtt_ms` → ocean current speed, Honeypot/Kraken alert with `is_simulation`).
- Create: `video/src/scenes/Scene04CoreLayer.tsx` — Animations `4A`–`4E` (Rust+WASM `ARCHITECT:v1.0.0` `spec_sha256`, `1 Hz` Haversine wavefronts mutating buoy digits, 4-tier fractal `Quadkey u64` zoom `T1→T4`, WASM local stealth vault + `ZeroizeOnDrop` + `503 fail-closed`, dual output Merkle/Ed25519 + BIP-39/BIP-32/AES-256).
- Create: `video/src/scenes/Scene05ProductsDepths.tsx` — Animations `5A`–`5E` (`La Superficie` 1 digit/sec forge, 3D Matrix underwater ecosystems saltwater/freshwater/estuaries/abyssal, swimming fish serendipity opening Video/Photo/Reel/Link cards with upper physical mirror, shareable `(lat, lon)` virtual location dual-phone teleport, `physical_only` radar + Brands Digital Stream + DaaS heatmap/Top-5/API keys).
- Create: `video/src/scenes/Scene06CryptoClosing.tsx` — Animations `6A`–`6C` (`$DTK` Merkle-verified chain + anti-Sybil `kyc_id_verified` + `DigitalPulseStream` continuity, Apache-2.0 3-pillar audit, Grand Finale 4-layer tower `1 Hz` pulse + `EARTH ↔ HEART` → `DigitalTerraKey`).
- Create: `video/src/DigitalTerraKeyVideo.tsx`, `video/src/Root.tsx`, `video/src/index.ts` — Composition wiring and Remotion entrypoint.

---

### Task 1: Project Scaffolding, `.gitignore`, Visual Tokens & Narration Script

**Files:**
- Modify: `.gitignore`
- Create: `video/package.json`
- Create: `video/tsconfig.json`
- Create: `video/remotion.config.ts`
- Create: `video/src/tokens.ts`
- Create: `video/script/narration.json`

**Interfaces:**
- Produces:
  - `video/src/tokens.ts`: exports `VIDEO_WIDTH`, `VIDEO_HEIGHT`, `VIDEO_FPS`, `COLORS`, `FONTS`, `SAFE_ZONE`.
  - `video/script/narration.json`: JSON schema `{ voice, targetDurationSec, scenes: [{ id, layerTag, title, accent, transitionOut, beats: [{ id, text, footerLabel, footerValue, sfx }] }] }` containing exactly 6 scenes and 28 beats.

- [ ] **Step 1: Update `.gitignore` for video build artifacts**
  Append `video/node_modules/`, `video/out/`, `video/public/audio/`, and `video/.remotion/` to `.gitignore`.

- [ ] **Step 2: Create `video/package.json`, `video/tsconfig.json`, and `video/remotion.config.ts`**
  Configure Remotion 4 (`remotion@^4.0.280`, `@remotion/cli@^4.0.280`, `@remotion/bundler@^4.0.280`, `react@^18.3.1`, `react-dom@^18.3.1`, `typescript@^5.7.2`, `@types/react@^18.3.12`) and point Remotion's browser executable to `/Applications/Google Chrome.app/Contents/MacOS/Google Chrome` with H.264 `yuv420p` defaults.

- [ ] **Step 3: Create `video/src/tokens.ts`**
  Define exact color tokens (`bgAbyss` through `textSecondary`), font stacks (`display`, `body`, `mono`), and `SAFE_ZONE` geometry (`top: 110`, `stageTop: 270`, `stageBottom: 1400`, `footerTop: 1416`, `footerBottom: 1616`, `left: 56`, `right: 112`).

- [ ] **Step 4: Create `video/script/narration.json` with all 6 scenes and 28 beats**
  Populate all 28 beats verbatim from the approved spec with structured `footerLabel`, `footerValue`, and `sfx` tags (`sweep`, `pulse_1hz`, `sonar`, `laser_cut`, `heart_fade`, `kraken_hit`, `share_ping`, `bloom`, `chime`).

- [ ] **Step 5: Install dependencies and verify schema**
  Run:
  ```bash
  cd /Users/baudelio/Documents/ChatGPT/CRIPTOKEY/video && npm install
  python3 -c "import json; d=json.load(open('script/narration.json')); b=[x for s in d['scenes'] for x in s['beats']]; print('scenes:', len(d['scenes']), 'beats:', len(b), 'words:', sum(len(x['text'].split()) for x in b)); assert len(d['scenes'])==6 and len(b)==28"
  ```
  Expected: `scenes: 6 beats: 28 words: ~885` and exit code `0`.

- [ ] **Step 6: Commit Task 1**
  ```bash
  git add -- .gitignore video/package.json video/package-lock.json video/tsconfig.json video/remotion.config.ts video/src/tokens.ts video/script/narration.json
  git commit -m "feat(video): scaffold Remotion 9:16 project, design tokens, and 6-minute narration script"
  ```

---

### Task 2: Neural Voiceover Pipeline, 6:00 Calibration, Timeline Codegen & Soundscape Mastering

**Files:**
- Create: `video/scripts/generate_audio.py`
- Create: `video/scripts/validate_timeline.py`
- Create: `video/scripts/generate_soundscape.py`
- Generated (gitignored audio + committed timeline): `video/src/timeline.generated.ts`, `video/public/audio/beats/*.mp3`, `video/public/audio/master_audio.wav`

**Interfaces:**
- Consumes: `video/script/narration.json`
- Produces:
  - `video/src/timeline.generated.ts`: exports `BeatTiming`, `SceneTiming`, `TIMELINE` (`fps`, `totalFrames`, `totalSeconds`, `scenes`, `beats`).
  - `video/public/audio/master_audio.wav`: 48 kHz stereo PCM audio track normalized to `-14 LUFS`, exact length matching `TIMELINE.totalSeconds`.

- [ ] **Step 1: Write `video/scripts/validate_timeline.py` first (failing check)**
  Validates:
  - `video/src/timeline.generated.ts` parses cleanly (via companion `video/public/audio/timeline.json` and TS consistency check).
  - Exactly `6` scenes and `28` beats exist matching `narration.json`.
  - Every `beats/<id>.mp3` exists, size `>= 2048` bytes, decodes via `ffprobe`.
  - No beat overlaps (`prev.endFrame <= next.startFrame`).
  - `totalSeconds` in `[358.0, 362.0]` (`totalFrames` in `[10740, 10860]`).
  - When `--check-master` flag passed, verifies `master_audio.wav` exists, `48000 Hz`, `2` channels, duration within `±0.5 s` of `totalSeconds`.

- [ ] **Step 2: Run validator before audio generation to confirm failure**
  Run: `python3 video/scripts/validate_timeline.py`
  Expected: FAIL (`timeline.json` missing).

- [ ] **Step 3: Implement `video/scripts/generate_audio.py`**
  - Generates all 28 beats using `uvx --from edge-tts edge-tts --voice es-MX-DaliaNeural --rate <rate> --text <text> --write-media <mp3>` with 3 retries + exponential backoff.
  - Measures each MP3 duration using `ffprobe`.
  - Pass 1 runs at `+0%`. Computes natural sum + target pauses (`0.35 s` inter-beat, `0.70 s` inter-scene, `1.0 s` intro breath, `3.0 s` outro hold).
  - If outside `[358.5, 361.5] s`, calculates exact `--rate` adjustment (clamped `[-6%, +12%]`), re-synthesizes beats in parallel (`ThreadPoolExecutor(max_workers=4)`), and adjusts pause distribution proportionally so total lands cleanly within `[359.0, 361.0] s`.
  - Writes both `video/public/audio/timeline.json` and `video/src/timeline.generated.ts`.

- [ ] **Step 4: Run `generate_audio.py` and verify timeline validation passes**
  Run:
  ```bash
  python3 video/scripts/generate_audio.py
  python3 video/scripts/validate_timeline.py
  ```
  Expected: `28/28` beats synthesized cleanly, `totalSeconds` ~`360.0 s`, validator PASS.

- [ ] **Step 5: Implement `video/scripts/generate_soundscape.py` and master audio**
  - Uses pure Python (`wave`, `math`, `array`, `struct`, `subprocess`) + `ffmpeg` (zero extra pip dependencies!).
  - Builds 3 stems at `48 kHz` stereo:
    1. `voice_stem.wav`: places every beat MP3 at exact `startSec` via FFmpeg `adelay` + `amix` (or sample-exact concatenation with decoded PCM buffers so zero drift across 28 beats!).
    2. `music_stem.wav`: procedural evolving D-Dorian oceanic ambient-tech score (`D2/A2/F3/C4/E4` warm filtered pads, slow ocean swell LFO, subtle arpeggio pulses in Scenes 3–6, crisp `1.0 Hz` sub-heartbeat in Scene 1B, Scene 4, and Scene 6C, and intimate low-pass hushed pad during `s2_pulse_death`).
    3. `sfx_stem.wav`: crisp bespoke sound effects placed at exact beat/transition timestamps (orbital swoosh, ocean wave sweep, laser cut shimmer on `s3_two_char`, slow fading cardiac beep-to-flatline on `s2_pulse_death`, deep submarine sonar ping entering Scene 5, crystal share-chime on `s5_share_loc`, low Kraken rumble on `s3_kraken`, rising harmonic chord on finale).
  - Mixes stems in FFmpeg applying `sidechaincompress` (voice ducks music cleanly by ~6 dB), sums SFX at subtle balanced gain, applies `loudnorm=I=-14:TP=-1.5:LRA=11` → `video/public/audio/master_audio.wav`.

- [ ] **Step 6: Run `generate_soundscape.py` and validate master audio**
  Run:
  ```bash
  python3 video/scripts/generate_soundscape.py
  python3 video/scripts/validate_timeline.py --check-master
  ```
  Expected: PASS, `master_audio.wav` is 48 kHz stereo and matches `TIMELINE.totalSeconds ± 0.2 s`.

- [ ] **Step 7: Commit Task 2**
  ```bash
  git add -- video/scripts/generate_audio.py video/scripts/validate_timeline.py video/scripts/generate_soundscape.py video/src/timeline.generated.ts
  git commit -m "feat(video): add es-MX neural TTS pipeline, 6-minute timeline codegen, and mastered soundscape"
  ```

---

### Task 3: Shared Visual Architecture Components (`video/src/components/*`)

**Files:**
- Create: `video/src/components/BeatHelpers.ts`
- Create: `video/src/components/AbyssBackground.tsx`
- Create: `video/src/components/LayerChrome.tsx`
- Create: `video/src/components/SafeFooterCard.tsx`
- Create: `video/src/components/SceneTransition.tsx`

**Interfaces:**
- Consumes: `video/src/tokens.ts`, `video/src/timeline.generated.ts`
- Produces:
  - `BeatHelpers.ts`: `getBeatState(globalFrame, beatId)`, `getActiveBeat(globalFrame, sceneId)`, `clamp01(v)`, `easeOutCubic(t)`, `easeInOutCubic(t)`, `seededRand(seed)`.
  - `AbyssBackground`: `<AbyssBackground depth={0..1} accent={string} />`
  - `LayerChrome`: `<LayerChrome sceneIndex={0..5} layerTag={string} title={string} accent={string} />`
  - `SafeFooterCard`: `<SafeFooterCard label={string} value={string} accent={string} beatProgress={0..1} />`
  - `SceneTransition`: `<SceneTransition kind={TransitionKind} sceneStartFrame={number} sceneEndFrame={number} accent={string} />`

- [ ] **Step 1: Implement `BeatHelpers.ts`**
  Pure deterministic timing & interpolation helpers mapping Remotion's `useCurrentFrame()` directly to exact `TIMELINE.beats[beatId]` progress `[0..1]`, active beat lookup, and seeded deterministic particle generator.

- [ ] **Step 2: Implement `AbyssBackground.tsx`, `LayerChrome.tsx`, `SafeFooterCard.tsx`, and `SceneTransition.tsx`**
  Ensure every text element respects `SAFE_ZONE` margins (`x: 56..968`, `y: 110..1616`), high contrast (`>= 12:1` on primary text), clean glassmorphism, animated `1 Hz` heartbeat LED (`Math.exp(-((frame % 30) / 5))`), and smooth 21-frame continuous transitions.

- [ ] **Step 3: Verify TypeScript compilation**
  Run: `cd /Users/baudelio/Documents/ChatGPT/CRIPTOKEY/video && npx tsc --noEmit`
  Expected: Exit code `0`.

- [ ] **Step 4: Commit Task 3**
  ```bash
  git add -- video/src/components/BeatHelpers.ts video/src/components/AbyssBackground.tsx video/src/components/LayerChrome.tsx video/src/components/SafeFooterCard.tsx video/src/components/SceneTransition.tsx
  git commit -m "feat(video): add shared 9:16 oceanic chrome, safe-zone cards, and continuous transitions"
  ```

---

### Task 4: Scenes 1 & 2 — Context/`EARTH ↔ HEART` & Physical/Biological Layer + `DigitalPulseStream`

**Files:**
- Create: `video/src/scenes/Scene01Context.tsx`
- Create: `video/src/scenes/Scene02PhysicalLayer.tsx`

**Interfaces:**
- Consumes: `tokens.ts`, `timeline.generated.ts`, `components/*`
- Produces:
  - `Scene01Context`: React component rendering beats `s1_hook`, `s1_earth_heart`, `s1_agenda`, `s1_importance`.
  - `Scene02PhysicalLayer`: React component rendering beats `s2_buoys`, `s2_lighthouses`, `s2_fish_privacy`, `s2_fish_consume`, `s2_pulse_death`, `s2_players`.

- [ ] **Step 1: Implement `Scene01Context.tsx`**
  Build 4 dedicated custom SVG/CSS motion visuals synchronized to each beat:
  - `1A`: 12×12 animated pseudo-random bit matrix freezing under coral scanline into repeating geometric lock pattern.
  - `1B`: Animated letter-by-letter orbital rearrangement **`E A R T H`** → **`H E A R T`** with live `1 Hz` ECG heartbeat pulse expanding into **DigitalTerraKey**.
  - `1C`: 4-floor vertical glass architecture stack illuminating sequentially (`CAPA 1`→`CAPA 4`).
  - `1D`: 4 orbital rings (Oceanografía, Biología, Criptografía, Negocio) spiraling into `ARCHITECT:v1.0.0`.

- [ ] **Step 2: Implement `Scene02PhysicalLayer.tsx`**
  Build 6 dedicated custom animations synchronized to each beat:
  - `2A`: Dual sinusoidal wave surface with 3 bobbing buoys (`NOAA NDBC`, `Open-Meteo`, `USGS`), live telemetry traces (wave/pressure/seismic), condensing into `BuoyRoot`.
  - `2B`: Coastal lighthouse (`MXZLO`/`NLRTM`) sweeping volumetric light cone while AIS ship silhouettes dock and release hashed `MARITIME_DROP · 0 PII` capsules spawning expanding rings.
  - `2C`: Split-frame HMAC-SHA256 privacy barrier dissolving face/ID icon into pure hex `fish_id` spawning glowing fish.
  - `2D`: Bioluminescent fish `birth` flash, `heartbeat` ring, duplicate collision where crowned **MASTER** fish absorbs duplicate (`consume`), displaying translucent inner absorbed fish + animated verification diet bars (`h / d / s / m`).
  - `2E`: **`DigitalPulseStream`** life-to-flatline animation — glowing ECG heartbeat trail behind living fish gradually attenuating beat-by-beat (`ACTIVE → FADING → FLATLINE`), fish dissolving into drifting abyssal light particles, leaving verifiable stamp `PULSE ENDED · 0 PII`.
  - `2F`: Urban grid with rotating player probe radar stamping green `Ed25519` cryptographic badges onto discovered local shops.

- [ ] **Step 3: Verify TypeScript compilation**
  Run: `cd /Users/baudelio/Documents/ChatGPT/CRIPTOKEY/video && npx tsc --noEmit`
  Expected: Exit code `0`.

- [ ] **Step 4: Commit Task 4**
  ```bash
  git add -- video/src/scenes/Scene01Context.tsx video/src/scenes/Scene02PhysicalLayer.tsx
  git commit -m "feat(video): build Scene 1 (EARTH-HEART context) and Scene 2 (physical layer and DigitalPulseStream)"
  ```

---

### Task 5: Scenes 3 & 4 — Digital Tide/Brands API/2-Char Extractor & Rust+WASM Core

**Files:**
- Create: `video/src/scenes/Scene03DigitalLayer.tsx`
- Create: `video/src/scenes/Scene04CoreLayer.tsx`

**Interfaces:**
- Consumes: `tokens.ts`, `timeline.generated.ts`, `components/*`
- Produces:
  - `Scene03DigitalLayer`: renders beats `s3_tide`, `s3_brands_api`, `s3_two_char`, `s3_ping`, `s3_kraken`.
  - `Scene04CoreLayer`: renders beats `s4_architect`, `s4_wave`, `s4_zoom`, `s4_stealth`, `s4_dual`.

- [ ] **Step 1: Implement `Scene03DigitalLayer.tsx`**
  Build 5 dedicated custom animations:
  - `3A`: 4 parallel live streams (`GDELT`, `Wikimedia SSE`, `RSS`, `Geo Accounts`) flowing over geo grid.
  - `3B`: Golden `BRANDS REGISTER API` portal onboarding brand cards (`POST /v1/brands/stream`) and emitting structured packets into the tide.
  - `3C`: **Two-Char Extractor star animation** — displays real 64-char `SHA3-256` hex string in 4×16 grid, sweeps green laser scanner locking on first digit (`7`) and first hex letter (`f`) → glowing `7f` badge, while the other 62 chars scatter and fade (`96.87% DESCARTADO · IRREVERSIBLE`).
  - `3D`: Subsea cables pinging `Microsoft`, `Disney`, `Cloudflare`; animated `rtt_ms` gauge rising (`24 ms → 192 ms`) dynamically driving taller waves and faster underwater current vectors (`current_knots`).
  - `3E`: Coral Kraken tendrils striking a decoy honeypot node, launching radar alert rings with explicit `is_simulation` toggle indicator and extracting a defensive 2-char fragment.

- [ ] **Step 2: Implement `Scene04CoreLayer.tsx`**
  Build 5 dedicated custom animations:
  - `4A`: Hexagonal `Rust Native` + `WASM32` dual-engine reactor sealed with `ARCHITECT:v1.0.0` + scrolling `spec_sha256` verification bar.
  - `4B`: Geodesic map pulsing every exact `30` frames (`1.0 Hz`), expanding Haversine rings (`1,500 km/s`) from buoys/lighthouses that visibly flip neighbor buoys' 2-char badges (`7f → 3c → 9a`) on wavefront intersection.
  - `4C`: Continuous 4-stage fractal Morton `Quadkey u64` zoom (`T1_ORBIT 128-bit` → `T2_COASTAL 256-bit` → `T3_REEF 384-bit + Argon2id` → `T4_FACE_TO_FACE 512-bit, z=30, <1 mm`) paired with rising security meter.
  - `4D`: Isolated `WASM LOCAL` stealth vault capturing unpredictable luminous cursor micro-path behind a glowing firewall barrier (`0 BYTES AL SERVIDOR`), zeroing memory grid to `0x00` (`ZeroizeOnDrop`) and showing `FAIL-CLOSED 503` breaker.
  - `4E`: Symmetrical cryptographic output split: Left = Public Beacon (`BLAKE3` Merkle tree + `Ed25519`), Right = Derived Wallets (`BIP-39`, `BIP-32`, `SLIP-0010`, `X25519`, `AES-256`).

- [ ] **Step 3: Verify TypeScript compilation**
  Run: `cd /Users/baudelio/Documents/ChatGPT/CRIPTOKEY/video && npx tsc --noEmit`
  Expected: Exit code `0`.

- [ ] **Step 4: Commit Task 5**
  ```bash
  git add -- video/src/scenes/Scene03DigitalLayer.tsx video/src/scenes/Scene04CoreLayer.tsx
  git commit -m "feat(video): build Scene 3 (digital tide, Brands API, 2-char extractor) and Scene 4 (Rust+WASM Core)"
  ```

---

### Task 6: Scenes 5 & 6 + Master Video Wiring (`DigitalTerraKeyVideo.tsx`, `Root.tsx`, `index.ts`)

**Files:**
- Create: `video/src/scenes/Scene05ProductsDepths.tsx`
- Create: `video/src/scenes/Scene06CryptoClosing.tsx`
- Create: `video/src/DigitalTerraKeyVideo.tsx`
- Create: `video/src/Root.tsx`
- Create: `video/src/index.ts`

**Interfaces:**
- Consumes: `tokens.ts`, `timeline.generated.ts`, `components/*`, `scenes/*`, `public/audio/master_audio.wav`
- Produces: Remotion composition ID `DigitalTerraKeyExplainer` (`1080×1920`, `30 fps`, `TIMELINE.totalFrames`).

- [ ] **Step 1: Implement `Scene05ProductsDepths.tsx`**
  Build 5 dedicated custom animations:
  - `5A`: `La Superficie (v2.0.0)` stylized live map + interactive **Forja 1 dígito/seg** circular dial locking fragments every 30 frames.
  - `5B`: `Las Profundidades 3D Matrix (v3.0.0)` — perspective submarine corridor with deterministic green Matrix rain forming labeled underwater ecosystems (*Agua Salada* coral reefs, *Agua Dulce* turquoise lagoons, *Estuarios* API bridges, *Fosas Abisales*).
  - `5C`: **Fish Swimming Through URL Tide star animation** — bioluminescent fish swimming along glowing Matrix URL currents (`https://...`), popping open translucent floating media cards (**VIDEO**, **IMAGEN**, **REEL**, **ENLACE**) discovered serendipitously, crowned by a glowing horizontal reflection mirror projecting real physical topography above.
  - `5D`: **Shareable Virtual `(lat, lon)` star animation** — two sleek vertical phone frames; Phone A at `(20.6534°, -105.2253°)` surrounded by live digital ad cards launches a glowing coordinate pin in an arc into Phone B; Phone B snaps into mirror sync revealing identical digital ads with banner `"Como pasarle tu celular… sin pasárselo"`.
  - `5E`: Dual-layer physical/digital radar sweep illuminating amber `physical_only` businesses, morphing into commercial DaaS dashboard (**Live Brands Digital Stream**, `Quadkey` heatmap grid, animated **Top 5 Plazas** ranking, scoped `API Keys`).

- [ ] **Step 2: Implement `Scene06CryptoClosing.tsx`**
  Build 3 dedicated custom animations:
  - `6A`: `$DTK` Cryptocurrency (`v4.0.0`) chained blocks with `Ed25519` links, verified `BLAKE3` Merkle proof branch, `kyc_id_verified (0 PII)` anti-Sybil shield, and `DigitalPulseStream` continuity link to native wallets.
  - `6B`: `APACHE-2.0` emblem + 3 sequential animated audit badges (`0 PII` · `0 RETENCIÓN DE SECRETOS` · `VERIFICABLE ON-CHAIN`).
  - `6C`: Grand Finale — zoom-out showing the unified 4-layer vertical tower pulsing at `1 Hz`, transitioning into **`EARTH ↔ HEART`** → **`DigitalTerraKey`** (`digitalterrakey.com` · `ARCHITECT:v1.0.0`).

- [ ] **Step 3: Wire `DigitalTerraKeyVideo.tsx`, `Root.tsx`, and `index.ts`**
  Mount `<Audio src={staticFile('audio/master_audio.wav')} />`, sequence all 6 scenes from `TIMELINE.scenes`, layer continuous `SceneTransition` overlays at scene boundaries, and register `DigitalTerraKeyExplainer` in `Root.tsx`.

- [ ] **Step 4: Verify TypeScript compilation**
  Run: `cd /Users/baudelio/Documents/ChatGPT/CRIPTOKEY/video && npx tsc --noEmit`
  Expected: Exit code `0`.

- [ ] **Step 5: Commit Task 6**
  ```bash
  git add -- video/src/scenes/Scene05ProductsDepths.tsx video/src/scenes/Scene06CryptoClosing.tsx video/src/DigitalTerraKeyVideo.tsx video/src/Root.tsx video/src/index.ts
  git commit -m "feat(video): build Scene 5 (Matrix depths, fish navigation, shared lat/lon, DaaS), Scene 6, and composition root"
  ```

---

### Task 7: 16-Keyframe Visual Audit, Full 6:00 MP4 Render & Final Verification

**Files:**
- Create: `video/scripts/render_stills.mjs` (renders 16 representative frames across all 6 scenes + transitions)
- Generated (gitignored): `video/out/stills/*.png`, `video/out/digitalterrakey-explainer-9x16.mp4`

- [ ] **Step 1: Create `video/scripts/render_stills.mjs` and render 16 keyframe PNGs**
  Reads `timeline.json` and invokes `npx remotion still` at midpoints of key beats (`s1_hook`, `s1_earth_heart`, `s1_agenda`, `s2_buoys`, `s2_lighthouses`, `s2_fish_consume`, `s2_pulse_death`, `s3_brands_api`, `s3_two_char`, `s3_kraken`, `s4_wave`, `s4_zoom`, `s5_depths_ecosystem`, `s5_fish_serendipity`, `s5_share_loc`, `s5_radar_daas`, `s6_coin`, `s6_outro`).

- [ ] **Step 2: Visually inspect rendered PNG stills via `read_file`**
  Inspect key stills for legibility, contrast, safe-zone clearance, zero clipped text, and animation clarity. Fix any visual defects found and re-verify before full render.

- [ ] **Step 3: Render full 6:00 vertical 9:16 MP4**
  Run:
  ```bash
  cd /Users/baudelio/Documents/ChatGPT/CRIPTOKEY/video && npx remotion render src/index.ts DigitalTerraKeyExplainer out/digitalterrakey-explainer-9x16.mp4 --codec=h264 --pixel-format=yuv420p --audio-codec=aac --audio-bitrate=192k --crf=18 --concurrency=50%
  ```
  Expected: `100%` rendered cleanly to `/Users/baudelio/Documents/ChatGPT/CRIPTOKEY/video/out/digitalterrakey-explainer-9x16.mp4`.

- [ ] **Step 4: Run final `ffprobe` & extracted-frame verification**
  Run:
  ```bash
  ffprobe -v error -show_entries format=duration,size -show_entries stream=codec_type,codec_name,width,height,r_frame_rate,pix_fmt,sample_rate,channels -of json /Users/baudelio/Documents/ChatGPT/CRIPTOKEY/video/out/digitalterrakey-explainer-9x16.mp4
  ```
  Verify: `1080×1920`, `30/1` fps, `h264`, `yuv420p`, `aac`, `48000 Hz`, `2` channels, duration `358–362 s`, non-empty healthy file size. Extract 3 verification frames from the final MP4 with `ffmpeg` and inspect visually.

- [ ] **Step 5: Commit helper script & any visual polish fixes**
  ```bash
  git add -- video/scripts/render_stills.mjs
  git commit -m "chore(video): add keyframe audit script and verify 6-minute DigitalTerraKey MP4 render"
  ```
