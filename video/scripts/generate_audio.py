#!/usr/bin/env python3
"""Generate es-MX neural voiceover beats via edge-tts, calibrate to 6:00, emit timeline."""

from __future__ import annotations

import argparse
import json
import math
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor, as_completed
from pathlib import Path

VIDEO_DIR = Path(__file__).resolve().parent.parent


def resolve_paths(episode: str | None) -> tuple[Path, Path, Path, Path, Path, str]:
    if not episode:
        narration = VIDEO_DIR / "script" / "narration.json"
        audio_dir = VIDEO_DIR / "public" / "audio"
        timeline_ts = VIDEO_DIR / "src" / "timeline.generated.ts"
        tokens_import = "./tokens"
    else:
        narration = VIDEO_DIR / "script" / episode / "narration.json"
        audio_dir = VIDEO_DIR / "public" / "audio" / episode
        timeline_ts = VIDEO_DIR / "src" / "series" / episode / "timeline.generated.ts"
        tokens_import = "../../tokens"
    return (
        narration,
        audio_dir,
        audio_dir / "beats",
        audio_dir / "timeline.json",
        timeline_ts,
        tokens_import,
    )


BEATS_DIR = VIDEO_DIR / "public" / "audio" / "beats"


def probe_duration(path: Path) -> float:
    cmd = [
        "ffprobe",
        "-v",
        "error",
        "-show_entries",
        "format=duration",
        "-of",
        "default=noprint_wrappers=1:nokey=1",
        str(path),
    ]
    proc = subprocess.run(cmd, capture_output=True, text=True, check=True)
    return float(proc.stdout.strip())


def synth_one(beat_id: str, text: str, voice: str, rate_str: str) -> tuple[str, float]:
    out_path = BEATS_DIR / f"{beat_id}.mp3"
    last_err: Exception | None = None
    for attempt in range(1, 5):
        try:
            cmd = [
                "uvx",
                "--from",
                "edge-tts",
                "edge-tts",
                f"--voice={voice}",
                f"--rate={rate_str}",
                f"--text={text}",
                f"--write-media={out_path}",
            ]
            proc = subprocess.run(cmd, capture_output=True, text=True, timeout=60)
            if proc.returncode != 0:
                raise RuntimeError(f"edge-tts exit {proc.returncode}: {proc.stderr.strip()}")
            if not out_path.is_file() or out_path.stat().st_size < 2048:
                raise RuntimeError(f"Output too small for {beat_id}")
            dur = probe_duration(out_path)
            if dur < 1.0:
                raise RuntimeError(f"Duration too short ({dur:.2f}s) for {beat_id}")
            return beat_id, dur
        except Exception as exc:
            last_err = exc
            time.sleep(1.5 * attempt)
    raise RuntimeError(f"Failed synthesizing {beat_id} after 4 attempts: {last_err}")


def synthesize_all(beats: list[dict], voice: str, rate_pct: int) -> dict[str, float]:
    rate_str = f"{rate_pct:+d}%"
    print(f"[TTS] Synthesizing {len(beats)} beats with {voice} at rate={rate_str} ...")
    durations: dict[str, float] = {}
    with ThreadPoolExecutor(max_workers=4) as pool:
        futs = {
            pool.submit(synth_one, b["id"], b["text"], voice, rate_str): b["id"]
            for b in beats
        }
        for fut in as_completed(futs):
            bid, dur = fut.result()
            durations[bid] = dur
    return durations


def compute_schedule(
    narration: dict,
    durations: dict[str, float],
    target_sec: float,
    fps: int,
) -> dict:
    scenes_in = narration["scenes"]
    num_scenes = len(scenes_in)
    num_inter_scene = num_scenes - 1
    num_inter_beat = sum(len(s["beats"]) - 1 for s in scenes_in)
    total_speech = sum(durations.values())

    # Base breathing layout
    intro_pad = 1.0
    outro_pad = 3.2
    inter_beat_pad = 0.38
    inter_scene_pad = 0.85

    base_pauses = (
        intro_pad
        + outro_pad
        + num_inter_beat * inter_beat_pad
        + num_inter_scene * inter_scene_pad
    )
    delta = target_sec - (total_speech + base_pauses)

    # Smoothly absorb residual delta across pauses within natural documentary bounds
    if abs(delta) > 0.05:
        weight_sum = (num_inter_beat * 1.0) + (num_inter_scene * 2.0) + 3.0
        unit = delta / weight_sum
        inter_beat_pad = max(0.20, min(0.85, inter_beat_pad + unit * 1.0))
        inter_scene_pad = max(0.55, min(1.50, inter_scene_pad + unit * 2.0))
        outro_pad = max(2.2, min(5.0, outro_pad + unit * 2.5))
        intro_pad = max(0.6, min(1.8, intro_pad + unit * 0.5))

    cursor_sec = intro_pad
    beats_out: dict[str, dict] = {}
    scenes_out: list[dict] = []

    for s_idx, sc in enumerate(scenes_in):
        scene_start_sec = 0.0 if s_idx == 0 else cursor_sec - (inter_scene_pad * 0.45)
        scene_start_frame = int(round(scene_start_sec * fps))
        if scenes_out:
            scene_start_frame = scenes_out[-1]["endFrame"]
            scene_start_sec = scene_start_frame / fps

        beat_ids: list[str] = []
        for b_idx, b in enumerate(sc["beats"]):
            bid = b["id"]
            dur = durations[bid]
            b_start_frame = int(round(cursor_sec * fps))
            if b_idx == 0 and b_start_frame < scene_start_frame:
                b_start_frame = scene_start_frame
                cursor_sec = b_start_frame / fps
            b_dur_frames = max(30, int(math.ceil(dur * fps)))
            b_end_frame = b_start_frame + b_dur_frames
            beats_out[bid] = {
                "id": bid,
                "sceneId": sc["id"],
                "text": b["text"],
                "footerLabel": b["footerLabel"],
                "footerValue": b["footerValue"],
                "sfx": b["sfx"],
                "audioDurationSec": round(dur, 4),
                "startSec": round(b_start_frame / fps, 4),
                "endSec": round(b_end_frame / fps, 4),
                "startFrame": b_start_frame,
                "endFrame": b_end_frame,
                "durationFrames": b_dur_frames,
            }
            beat_ids.append(bid)
            cursor_sec = (b_end_frame / fps) + (
                inter_beat_pad if b_idx < len(sc["beats"]) - 1 else 0.0
            )

        if s_idx < num_scenes - 1:
            scene_end_sec = cursor_sec + (inter_scene_pad * 0.55)
            scene_end_frame = int(round(scene_end_sec * fps))
            cursor_sec += inter_scene_pad
        else:
            scene_end_sec = cursor_sec + outro_pad
            # Snap cleanly to exact target if within 1.5s
            if abs(scene_end_sec - target_sec) <= 1.8:
                scene_end_sec = target_sec
            scene_end_frame = int(round(scene_end_sec * fps))

        scenes_out.append(
            {
                "id": sc["id"],
                "index": s_idx,
                "layerTag": sc["layerTag"],
                "title": sc["title"],
                "accent": sc["accent"],
                "depth": sc["depth"],
                "transitionOut": sc["transitionOut"],
                "beatIds": beat_ids,
                "startFrame": scene_start_frame,
                "endFrame": scene_end_frame,
                "durationFrames": scene_end_frame - scene_start_frame,
                "startSec": round(scene_start_frame / fps, 4),
                "endSec": round(scene_end_frame / fps, 4),
            }
        )

    total_frames = scenes_out[-1]["endFrame"]
    total_seconds = round(total_frames / fps, 4)
    return {
        "brand": narration["brand"],
        "ticker": narration["ticker"],
        "domain": narration["domain"],
        "architectVersion": narration["architectVersion"],
        "voice": narration["voice"],
        "fps": fps,
        "totalFrames": total_frames,
        "totalSeconds": total_seconds,
        "totalSpeechSeconds": round(total_speech, 4),
        "scenes": scenes_out,
        "beats": beats_out,
    }


def write_ts(timeline: dict, timeline_ts: Path, tokens_import: str) -> None:
    timeline_ts.parent.mkdir(parents=True, exist_ok=True)
    payload = json.dumps(timeline, ensure_ascii=False, indent=2)
    ts = f"""// AUTO-GENERATED by video/scripts/generate_audio.py — do not edit manually.
import type {{ TransitionKind }} from '{tokens_import}';

export interface BeatTiming {{
  id: string;
  sceneId: string;
  text: string;
  footerLabel: string;
  footerValue: string;
  sfx: string;
  audioDurationSec: number;
  startSec: number;
  endSec: number;
  startFrame: number;
  endFrame: number;
  durationFrames: number;
}}

export interface SceneTiming {{
  id: string;
  index: number;
  layerTag: string;
  title: string;
  accent: string;
  depth: number;
  transitionOut: TransitionKind;
  beatIds: string[];
  startFrame: number;
  endFrame: number;
  durationFrames: number;
  startSec: number;
  endSec: number;
}}

export interface VideoTimeline {{
  brand: string;
  ticker: string;
  domain: string;
  architectVersion: string;
  voice: string;
  fps: number;
  totalFrames: number;
  totalSeconds: number;
  totalSpeechSeconds: number;
  scenes: SceneTiming[];
  beats: Record<string, BeatTiming>;
}}

export const TIMELINE: VideoTimeline = {payload} as VideoTimeline;
"""
    timeline_ts.write_text(ts, encoding="utf-8")


def main() -> int:
    global BEATS_DIR
    parser = argparse.ArgumentParser()
    parser.add_argument("--episode", default=None)
    args = parser.parse_args()

    narration_path, _audio_dir, beats_dir, timeline_json, timeline_ts, tokens_import = (
        resolve_paths(args.episode)
    )
    BEATS_DIR = beats_dir
    BEATS_DIR.mkdir(parents=True, exist_ok=True)

    narration = json.loads(narration_path.read_text(encoding="utf-8"))
    voice = narration["voice"]
    fps = int(narration["fps"])
    target_sec = float(narration["targetDurationSec"])
    flat_beats = [b for s in narration["scenes"] for b in s["beats"]]

    # Pass 1: neutral documentary rate (+0%)
    durations = synthesize_all(flat_beats, voice, rate_pct=0)
    total_speech = sum(durations.values())
    ideal_pauses = 1.0 + 3.2 + (len(flat_beats) - len(narration["scenes"])) * 0.38 + (len(narration["scenes"]) - 1) * 0.85
    natural_total = total_speech + ideal_pauses
    print(f"[TTS] Pass 1 speech={total_speech:.2f}s, natural_total={natural_total:.2f}s (target={target_sec:.1f}s)")

    # Pass 2: calibrate speech rate cleanly if outside natural pause window
    if not (target_sec - 4.0 <= natural_total <= target_sec + 4.0):
        target_speech = target_sec - ideal_pauses
        rate_pct = int(round(((total_speech / target_speech) - 1.0) * 100.0))
        rate_pct = max(-10, min(16, rate_pct))
        if rate_pct != 0:
            durations = synthesize_all(flat_beats, voice, rate_pct=rate_pct)
            total_speech = sum(durations.values())
            print(f"[TTS] Pass 2 (rate={rate_pct:+d}%) speech={total_speech:.2f}s")

    timeline = compute_schedule(narration, durations, target_sec=target_sec, fps=fps)
    timeline_json.write_text(json.dumps(timeline, ensure_ascii=False, indent=2), encoding="utf-8")
    write_ts(timeline, timeline_ts, tokens_import)

    print(
        f"[TTS] Timeline ready: {timeline['totalSeconds']:.2f}s "
        f"({timeline['totalFrames']} frames @ {fps} fps, speech={timeline['totalSpeechSeconds']:.2f}s)"
    )
    for sc in timeline["scenes"]:
        print(
            f"  - {sc['id']}: {sc['startSec']:6.2f}s -> {sc['endSec']:6.2f}s "
            f"({sc['endSec']-sc['startSec']:5.2f}s, {len(sc['beatIds'])} beats)"
        )
    return 0


if __name__ == "__main__":
    sys.exit(main())
