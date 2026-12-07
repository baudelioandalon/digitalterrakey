#!/usr/bin/env python3
"""Master soundscapes in parallel and render Remotion 9:16 DigitalTerraKey Shorts from a shared bundle."""

from __future__ import annotations

import argparse
import concurrent.futures
import json
import subprocess
import sys
import tempfile
import time
from pathlib import Path

VIDEO_DIR = Path(__file__).resolve().parent.parent
CATALOG_PATH = VIDEO_DIR / "public" / "shorts" / "catalog.json"
OUT_DIR = VIDEO_DIR / "out" / "shorts"
BUNDLE_DIR = VIDEO_DIR / ".remotion-bundle"
SOUNDSCAPE_SCRIPT = Path(__file__).resolve().parent / "generate_soundscape.py"


def master_one_short(short_id: str, force: bool) -> str:
    audio_dir = VIDEO_DIR / "public" / "audio" / "shorts" / short_id
    master_wav = audio_dir / "master_audio.wav"
    if not force and master_wav.is_file() and master_wav.stat().st_size > 100_000:
        return f"{short_id}: skipped"
    subprocess.run(
        [sys.executable, str(SOUNDSCAPE_SCRIPT), "--episode", f"shorts/{short_id}"],
        check=True,
        capture_output=True,
        text=True,
    )
    return f"{short_id}: mastered"


def render_one_short(item: dict, force: bool, crf: int) -> str:
    sid = item["shortId"]
    num = int(item["number"])
    out_mp4 = OUT_DIR / f"DTK-S{num:02d}-{sid}.mp4"
    if not force and out_mp4.is_file() and out_mp4.stat().st_size > 200_000:
        return f"{sid}: skipped"

    tl_path = VIDEO_DIR / "public" / "audio" / "shorts" / sid / "timeline.json"
    timeline = json.loads(tl_path.read_text(encoding="utf-8"))
    props = {"shortId": sid, "timeline": timeline, "visual": item}

    with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False, encoding="utf-8") as tf:
        json.dump(props, tf, ensure_ascii=False)
        props_file = Path(tf.name)

    try:
        t0 = time.time()
        cmd = [
            "npx",
            "remotion",
            "render",
            str(BUNDLE_DIR),
            "DigitalTerraKeyShort",
            str(out_mp4),
            f"--props={props_file}",
            f"--port={3100 + num}",
            "--codec=h264",
            "--pixel-format=yuv420p",
            "--audio-codec=aac",
            "--audio-bitrate=192k",
            f"--crf={crf}",
            "--image-format=jpeg",
            "--jpeg-quality=92",
            "--x264-preset=veryfast",
            "--concurrency=2",
            "--log=error",
        ]
        subprocess.run(cmd, cwd=VIDEO_DIR, check=True)
        return f"{sid}: rendered {out_mp4.name} in {time.time() - t0:.1f}s"
    finally:
        props_file.unlink(missing_ok=True)


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--start", type=int, default=1)
    parser.add_argument("--end", type=int, default=85)
    parser.add_argument("--master-only", action="store_true")
    parser.add_argument("--render-only", action="store_true")
    parser.add_argument("--bundle", action="store_true", help="(Re)build shared Remotion bundle")
    parser.add_argument("--force", action="store_true")
    parser.add_argument("--crf", type=int, default=20)
    parser.add_argument("--audio-workers", type=int, default=6)
    parser.add_argument("--render-workers", type=int, default=5)
    args = parser.parse_args()

    catalog = json.loads(CATALOG_PATH.read_text(encoding="utf-8"))
    selected = [c for c in catalog if args.start <= int(c["number"]) <= args.end]
    OUT_DIR.mkdir(parents=True, exist_ok=True)

    if not args.render_only:
        t0 = time.time()
        with concurrent.futures.ThreadPoolExecutor(max_workers=args.audio_workers) as ex:
            futs = [ex.submit(master_one_short, c["shortId"], args.force) for c in selected]
            for f in concurrent.futures.as_completed(futs):
                print("[AUDIO]", f.result(), flush=True)
        print(f"[AUDIO] Completed {len(selected)} masters in {time.time() - t0:.1f}s", flush=True)

    if args.master_only:
        return 0

    if args.bundle or not BUNDLE_DIR.is_dir():
        print(f"[BUNDLE] Building shared Remotion bundle -> {BUNDLE_DIR}", flush=True)
        subprocess.run(
            ["npx", "remotion", "bundle", "src/index.ts", "--out-dir", str(BUNDLE_DIR)],
            cwd=VIDEO_DIR,
            input="n\n",
            text=True,
            check=True,
        )

    t_ren = time.time()
    with concurrent.futures.ThreadPoolExecutor(max_workers=args.render_workers) as ex:
        futs = [ex.submit(render_one_short, item, args.force, args.crf) for item in selected]
        for idx, f in enumerate(concurrent.futures.as_completed(futs), start=1):
            print(f"[RENDER {idx}/{len(selected)}] {f.result()}", flush=True)
    print(f"[RENDER] Completed {len(selected)} Shorts in {time.time() - t_ren:.1f}s total", flush=True)

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
