# DigitalTerraKey Episode 1 (16:9, 9:00) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build and render **Episode 1 — *El Corazón de la Tierra*** (`09:00` exact = `540.0 s`, `16,200` frames at `30 fps`, widescreen `1920×1080`) as the first installment of the 4-episode DigitalTerraKey documentary miniseries, embedding the real-economy `$DTK` exchange flow and upgrading the `video/` scripts to cleanly support multi-episode rendering alongside the existing `9:16` video.

**Architecture:** Extend `generate_audio.py`, `validate_timeline.py`, `generate_soundscape.py`, and `render_stills.mjs` with `--episode ep01` parameter routing (`video/script/ep01/narration.json` → `video/public/audio/ep01/` + `video/src/series/ep01/timeline.generated.ts`). Create reusable `1920×1080` widescreen chrome components under `video/src/series/shared/` and 5 dedicated animated act components under `video/src/series/ep01/scenes/`. Register composition `DigitalTerraKeyEp01` in `video/src/Root.tsx` and render to `video/out/digitalterrakey-ep01-el-corazon-de-la-tierra-16x9.mp4`.

**Tech Stack:** Node 24, Remotion 4 (`remotion`, `@remotion/cli`, `@remotion/bundler`, `@remotion/renderer`), React 18, TypeScript 5, Python 3, `uvx edge-tts`, FFmpeg / FFprobe, local Google Chrome.

**Spec:** [2026-12-06-digitalterrakey-miniseries-design.md](file:///Users/baudelio/Documents/ChatGPT/CRIPTOKEY/docs/superpowers/specs/2026-12-06-digitalterrakey-miniseries-design.md)

## Global Constraints

- Resolution & cadence: `1920×1080` (`16:9`), `30 fps`, target `540.0 s ± 2.0 s` (`16,140–16,260` frames), H.264 `yuv420p` + AAC `48 kHz` stereo.
- Brand & native currency: **DigitalTerraKey** (`$DTK`, `digitalterrakey.com`), zero fiat-only pricing; real economy explicitly anchored to `$DTK` as native currency of exchange.
- Preserve existing `9:16` composition (`DigitalTerraKeyExplainer`) compiling cleanly with `npx tsc --noEmit`.
- Narrator voice: `es-MX-DaliaNeural` via `edge-tts`, zero corrupt/empty clips, mastered to `-14 LUFS` with voice-triggered sidechain ducking.
- Explicit git staging (`git add -- <specific-files>`) and clean imperative commits.

---

### Task 1: Multi-Episode Script Routing + Episode 1 Narration & Audio Mastering (`540 s`)

**Files:**
- Modify: `video/scripts/generate_audio.py`
- Modify: `video/scripts/validate_timeline.py`
- Modify: `video/scripts/generate_soundscape.py`
- Modify: `video/scripts/render_stills.mjs`
- Create: `video/script/ep01/narration.json`
- Generated: `video/src/series/ep01/timeline.generated.ts`, `video/public/audio/ep01/master_audio.wav`

- [ ] **Step 1: Add `--episode` CLI flag support to `generate_audio.py`, `validate_timeline.py`, `generate_soundscape.py`, and `render_stills.mjs`**
  Default (no `--episode`) preserves existing `9:16` paths (`script/narration.json`, `public/audio/`, `src/timeline.generated.ts`). Passing `--episode ep01` resolves `script/ep01/narration.json`, `public/audio/ep01/`, and `src/series/ep01/timeline.generated.ts` (adjusting relative `import type { TransitionKind } from '../../tokens'` cleanly).
  Update `validate_timeline.py` so `expected_acts` matches `len(narration["scenes"])` and `expected_beats` matches total beats dynamically (`5` acts / `24` beats for `ep01`, `6` scenes / `31` beats for legacy).

- [ ] **Step 2: Author `video/script/ep01/narration.json` (5 acts, 24 beats, ~1,300 words calibrated for 9:00)**
  Cover all 24 beats defined in Section 3 of the miniseries spec:
  - Act 1 (`5` beats): PRNG paradox, Thermodynamics vs Silicon, `EARTH ↔ HEART` (`1.0 Hz`), 4-Episode Map, 4 Audiences.
  - Act 2 (`5` beats): 4 Sensor Networks, NOAA NDBC + BuoyCAM, NOAA CO-OPS + Open-Meteo + USGS, `BuoyRoot` BLAKE3 step-by-step, Circuit Breakers & Resilience.
  - Act 3 (`4` beats): 6 `UN/LOCODE` Lighthouses, Digitraffic AIS, Hashed Customs `MARITIME_DROP 0 PII`, Lighthouse Expanding Wavefront.
  - Act 4 (`6` beats): HMAC Zero-PII Barrier (`0 fotos / 0 INE`), `birth` + `heartbeat` Receipts, Biological `consume` (`Master > Age`), Absorbed Lineage & `h/d/s/m` Diet, Living `DigitalPulseStream`, Death Pulse Attenuation & Cryptographic Continuity.
  - Act 5 (`4` beats): Player Probes (`Ed25519`), Real Economy Entering System (ports, local stores, mercaditos, brands), **`$DTK` Native Exchange Currency**, Episode 2 Bridge.

- [ ] **Step 3: Run audio generation, soundscape mastering, and validation for `ep01`**
  Run:
  ```bash
  cd /Users/baudelio/Documents/ChatGPT/CRIPTOKEY/video
  python3 scripts/generate_audio.py --episode ep01
  python3 scripts/validate_timeline.py --episode ep01
  python3 scripts/generate_soundscape.py --episode ep01
  python3 scripts/validate_timeline.py --episode ep01 --check-master
  ```
  Expected: `TIMELINE VALIDATION OK: 5 scenes, 24 beats, ~540.00s (16200 frames @ 30 fps) + master_audio.wav verified`.

- [ ] **Step 4: Commit Task 1**
  ```bash
  git add -- video/scripts/generate_audio.py video/scripts/validate_timeline.py video/scripts/generate_soundscape.py video/scripts/render_stills.mjs video/script/ep01/narration.json video/src/series/ep01/timeline.generated.ts
  git commit -m "feat(video): add multi-episode pipeline and calibrated 9:00 audio for Episode 1"
  ```

---

### Task 2: Widescreen `16:9` Shared Architecture (`video/src/series/shared/*`)

**Files:**
- Create: `video/src/series/shared/Tokens16x9.ts`
- Create: `video/src/series/shared/WidescreenAbyssBackground.tsx`
- Create: `video/src/series/shared/WidescreenChrome.tsx`
- Create: `video/src/series/shared/WidescreenFooterCard.tsx`
- Create: `video/src/series/shared/WidescreenTransition.tsx`

- [ ] **Step 1: Implement `Tokens16x9.ts` and `WidescreenAbyssBackground.tsx`**
  `1920×1080` dimensions, `WIDE_ZONE` coordinates (`top: 28`, `stageTop: 132`, `stageBottom: 916`, `stageW: 1792`, `stageH: 784`, `footerTop: 932`, `footerBottom: 1050`), panoramic oceanic gradient, geodesic horizon grid, sonar rings, and bioluminescent particles.

- [ ] **Step 2: Implement `WidescreenChrome.tsx`, `WidescreenFooterCard.tsx`, and `WidescreenTransition.tsx`**
  5-act horizontal progress header (`EP. 01/04`), live `1.0 Hz` pulse LED, episode clock (`00:00 / 09:00`), panoramic bottom footer card with discipline pill, and smooth `16:9` spatial transitions (`orbital-drop`, `buoy-pulse`, `lighthouse-sweep`, `bio-dive`, `economy-bridge`).

- [ ] **Step 3: Typecheck shared `16:9` components**
  Run: `cd /Users/baudelio/Documents/ChatGPT/CRIPTOKEY/video && npx tsc --noEmit`
  Expected: Exit code `0`.

- [ ] **Step 4: Commit Task 2**
  ```bash
  git add -- video/src/series/shared/Tokens16x9.ts video/src/series/shared/WidescreenAbyssBackground.tsx video/src/series/shared/WidescreenChrome.tsx video/src/series/shared/WidescreenFooterCard.tsx video/src/series/shared/WidescreenTransition.tsx
  git commit -m "feat(video): add 1920x1080 widescreen documentary chrome and transitions"
  ```

---

### Task 3: Build All 5 Widescreen Acts of Episode 1 + Root Composition

**Files:**
- Create: `video/src/series/ep01/scenes/Ep1Act1Prologue.tsx` (Beats 1–5)
- Create: `video/src/series/ep01/scenes/Ep1Act2Buoys.tsx` (Beats 6–10)
- Create: `video/src/series/ep01/scenes/Ep1Act3Lighthouses.tsx` (Beats 11–14)
- Create: `video/src/series/ep01/scenes/Ep1Act4FishPulse.tsx` (Beats 15–20)
- Create: `video/src/series/ep01/scenes/Ep1Act5EconomyBridge.tsx` (Beats 21–24)
- Create: `video/src/series/ep01/Episode01Video.tsx`
- Modify: `video/src/Root.tsx`

- [ ] **Step 1: Build `Ep1Act1Prologue.tsx` & `Ep1Act2Buoys.tsx`**
  Panoramic `1792×784` custom SVG motion graphics for every single beat (1–10): PRNG period matrix, split-screen Silicon vs Thermodynamics, kinetic `EARTH ↔ HEART` globe, 4-episode miniseries roadmap, 4-discipline convergence, global 4-network buoy map, NOAA NDBC + BuoyCAM breakdown, CO-OPS / Open-Meteo / USGS triple column, step-by-step `BuoyRoot` BLAKE3 pipeline, and circuit-breaker resilience diagram.

- [ ] **Step 2: Build `Ep1Act3Lighthouses.tsx` & `Ep1Act4FishPulse.tsx`**
  Panoramic animations for beats 11–20: 6 real `UN/LOCODE` lighthouses (`MXZLO`, `MXVER`, `USLAX`, `NLRTM`, `SGSIN`, `FIHEL`), Digitraffic AIS vessel trajectories, `MARITIME_DROP 0 PII` customs hashing funnel, expanding port wavefronts, LFPDPPP/GDPR HMAC shield (`0 fotos / 0 INE`), `birth`/`heartbeat` tick ledger, biological `consume` dual-rule simulator (`Master > Age`), absorbed-fish interior + `h/d/s/m` diet histogram, vibrant living `DigitalPulseStream`, and deeply clear attenuation-to-flatline life cycle animation for cryptographic continuity/inheritance.

- [ ] **Step 3: Build `Ep1Act5EconomyBridge.tsx`, `Episode01Video.tsx`, and register `DigitalTerraKeyEp01` in `Root.tsx`**
  Beats 21–24: side-by-side `anonymous_digital` vs `facecheck_kyc_verified` player probes stamping `SignedPlaceBeacon (Ed25519)`, panoramic **Real Economy Embedded Flow** (ports, local shops, WhatsApp→Mercaditos, brands), **`$DTK` Native Currency Settlement Engine**, and Episode 2 bridge preview.

- [ ] **Step 4: Typecheck entire project**
  Run: `cd /Users/baudelio/Documents/ChatGPT/CRIPTOKEY/video && npx tsc --noEmit`
  Expected: Exit code `0`.

- [ ] **Step 5: Commit Task 3**
  ```bash
  git add -- video/src/series/ep01/Episode01Video.tsx video/src/series/ep01/scenes/Ep1Act1Prologue.tsx video/src/series/ep01/scenes/Ep1Act2Buoys.tsx video/src/series/ep01/scenes/Ep1Act3Lighthouses.tsx video/src/series/ep01/scenes/Ep1Act4FishPulse.tsx video/src/series/ep01/scenes/Ep1Act5EconomyBridge.tsx video/src/Root.tsx
  git commit -m "feat(video): build all 5 widescreen acts of Episode 1 with real-economy $DTK flow"
  ```

---

### Task 4: Visual Keyframe Audit, Full `1920×1080` Render & Final Verification

- [ ] **Step 1: Render 12 `1920×1080` keyframe stills for Episode 1**
  Run: `node /Users/baudelio/Documents/ChatGPT/CRIPTOKEY/video/scripts/render_stills.mjs --episode ep01`
  Inspect keyframes across all 5 acts using `read_file`, fix any spacing/clipping issues, re-typecheck, and commit polish.

- [ ] **Step 2: Render full `09:00` `1920×1080` MP4**
  Run:
  ```bash
  cd /Users/baudelio/Documents/ChatGPT/CRIPTOKEY/video && npx remotion render src/index.ts DigitalTerraKeyEp01 out/digitalterrakey-ep01-el-corazon-de-la-tierra-16x9.mp4 --port=3141 --codec=h264 --pixel-format=yuv420p --audio-codec=aac --audio-bitrate=192k --crf=19 --x264-preset=veryfast --jpeg-quality=90 --concurrency=6
  ```

- [ ] **Step 3: Final `ffprobe`, loudness, SHA-256, and extracted-frame verification**
  Confirm `1920×1080`, `30 fps`, `16,200` frames (`540.0 s`), `AAC 48 kHz stereo`, clean loudness, extract 4 verification frames from the final MP4, visually inspect them, and open in QuickTime.
