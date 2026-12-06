#!/usr/bin/env python3
"""Validate generated timeline, neural TTS beat clips, and mastered audio."""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
from pathlib import Path

VIDEO_DIR = Path(__file__).resolve().parent.parent


def resolve_paths(episode: str | None) -> tuple[Path, Path, Path, Path, Path]:
    if not episode:
        narration = VIDEO_DIR / "script" / "narration.json"
        audio_dir = VIDEO_DIR / "public" / "audio"
        timeline_ts = VIDEO_DIR / "src" / "timeline.generated.ts"
    else:
        narration = VIDEO_DIR / "script" / episode / "narration.json"
        audio_dir = VIDEO_DIR / "public" / "audio" / episode
        timeline_ts = VIDEO_DIR / "src" / "series" / episode / "timeline.generated.ts"
    return (
        narration,
        audio_dir / "timeline.json",
        timeline_ts,
        audio_dir / "beats",
        audio_dir / "master_audio.wav",
    )


def ffprobe_json(path: Path) -> dict:
    cmd = [
        "ffprobe",
        "-v",
        "error",
        "-show_entries",
        "format=duration,size",
        "-show_entries",
        "stream=codec_type,codec_name,sample_rate,channels",
        "-of",
        "json",
        str(path),
    ]
    proc = subprocess.run(cmd, capture_output=True, text=True, check=True)
    return json.loads(proc.stdout)


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--episode", default=None)
    parser.add_argument("--check-master", action="store_true")
    args = parser.parse_args()

    NARRATION_PATH, TIMELINE_JSON, TIMELINE_TS, BEATS_DIR, MASTER_WAV = resolve_paths(
        args.episode
    )
    errors: list[str] = []

    if not NARRATION_PATH.is_file():
        print(f"FAIL: missing {NARRATION_PATH}")
        return 1
    if not TIMELINE_JSON.is_file():
        print(f"FAIL: missing {TIMELINE_JSON}")
        return 1
    if not TIMELINE_TS.is_file():
        print(f"FAIL: missing {TIMELINE_TS}")
        return 1

    narration = json.loads(NARRATION_PATH.read_text(encoding="utf-8"))
    timeline = json.loads(TIMELINE_JSON.read_text(encoding="utf-8"))

    expected_scenes = narration["scenes"]
    expected_beats = [b["id"] for s in expected_scenes for b in s["beats"]]

    scenes = timeline.get("scenes", [])
    beats = timeline.get("beats", {})

    if len(scenes) != len(expected_scenes):
        errors.append(f"Expected {len(expected_scenes)} scenes, got {len(scenes)}")

    if len(beats) != len(expected_beats):
        errors.append(f"Expected {len(expected_beats)} beats, got {len(beats)}")

    fps = timeline.get("fps")
    if fps != 30:
        errors.append(f"Expected fps=30, got {fps}")

    target_sec = float(narration.get("targetDurationSec", 360.0))
    min_sec, max_sec = target_sec - 2.0, target_sec + 2.0
    min_frames, max_frames = int(min_sec * 30), int(max_sec * 30)

    total_seconds = float(timeline.get("totalSeconds", 0))
    total_frames = int(timeline.get("totalFrames", 0))
    if not (min_sec <= total_seconds <= max_sec):
        errors.append(
            f"totalSeconds={total_seconds:.3f} out of target range [{min_sec:.1f}, {max_sec:.1f}]"
        )
    if not (min_frames <= total_frames <= max_frames):
        errors.append(
            f"totalFrames={total_frames} out of target range [{min_frames}, {max_frames}]"
        )

    prev_end_frame = 0
    for bid in expected_beats:
        b = beats.get(bid)
        if not b:
            errors.append(f"Missing beat in timeline: {bid}")
            continue
        if b["startFrame"] < prev_end_frame:
            errors.append(
                f"Overlap on {bid}: startFrame={b['startFrame']} < prev_end={prev_end_frame}"
            )
        if b["endFrame"] <= b["startFrame"]:
            errors.append(f"Invalid frame span on {bid}: {b}")
        prev_end_frame = b["endFrame"]

        mp3_path = BEATS_DIR / f"{bid}.mp3"
        if not mp3_path.is_file():
            errors.append(f"Missing audio file: {mp3_path}")
            continue
        if mp3_path.stat().st_size < 2048:
            errors.append(f"Audio clip too small ({mp3_path.stat().st_size} B): {mp3_path}")
            continue
        try:
            info = ffprobe_json(mp3_path)
            dur = float(info["format"]["duration"])
            if dur < 1.0:
                errors.append(f"Audio clip suspiciously short ({dur:.2f}s): {bid}")
        except Exception as exc:
            errors.append(f"ffprobe failed on {mp3_path}: {exc}")

    # Verify scenes cover their beats without overlaps
    prev_scene_end = 0
    for sc in scenes:
        if sc["startFrame"] < prev_scene_end:
            errors.append(f"Scene overlap on {sc['id']}")
        for bid in sc["beatIds"]:
            b = beats[bid]
            if b["startFrame"] < sc["startFrame"] or b["endFrame"] > sc["endFrame"]:
                errors.append(f"Beat {bid} exceeds bounds of scene {sc['id']}")
        prev_scene_end = sc["endFrame"]

    if scenes and scenes[-1]["endFrame"] != total_frames:
        errors.append(
            f"Last scene endFrame ({scenes[-1]['endFrame']}) != totalFrames ({total_frames})"
        )

    if args.check_master:
        if not MASTER_WAV.is_file():
            errors.append(f"Missing mastered audio: {MASTER_WAV}")
        else:
            info = ffprobe_json(MASTER_WAV)
            dur = float(info["format"]["duration"])
            streams = [s for s in info.get("streams", []) if s.get("codec_type") == "audio"]
            if not streams:
                errors.append("master_audio.wav has no audio stream")
            else:
                st = streams[0]
                if int(st.get("sample_rate", 0)) != 48000:
                    errors.append(f"Expected 48000 Hz, got {st.get('sample_rate')}")
                if int(st.get("channels", 0)) != 2:
                    errors.append(f"Expected 2 channels, got {st.get('channels')}")
            if abs(dur - total_seconds) > 0.5:
                errors.append(
                    f"master_audio.wav duration ({dur:.3f}s) diverges from timeline ({total_seconds:.3f}s)"
                )

    if errors:
        print("TIMELINE VALIDATION FAILED:")
        for e in errors:
            print(f"  - {e}")
        return 1

    print(
        f"TIMELINE VALIDATION OK: {len(scenes)} scenes, {len(beats)} beats, "
        f"{total_seconds:.2f}s ({total_frames} frames @ {fps} fps)"
        + (" + master_audio.wav verified" if args.check_master else "")
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
