#!/usr/bin/env python3
"""Batch zero-shot voice cloning synthesizer for DigitalTerraKey using Qwen3-TTS on Apple Silicon MLX.

Generates Spanish documentary voice beats matching the reference calm male narrator
(video/scripts/narrator_ref_10s.wav), applies phonetic normalization for technical
tokens, performs edge-silence cleanup & calibration, builds timeline.json +
timeline.generated.ts, and optionally masters soundscape stems.
"""

from __future__ import annotations

import argparse
import json
import math
import re
import subprocess
import sys
import tempfile
import time
from pathlib import Path
from typing import Any

import numpy as np
import soundfile as sf

VIDEO_DIR = Path(__file__).resolve().parent.parent
DEFAULT_REF_AUDIO = Path(__file__).resolve().parent / "narrator_ref_10s.wav"
DEFAULT_REF_TEXT = (
    "Imagina que hoy te dan un billete de cien dólares y te dicen: "
    "tienes que convertirlo en un millón. Sin herencias, sin lotería y sin pedirle prestado a nadie."
)
DEFAULT_MODEL = "mlx-community/Qwen3-TTS-12Hz-0.6B-Base-8bit"
VOICE_LABEL = "DTK-Narrator-Clone (Qwen3-TTS)"


# Order matters: longer/specific compounds before shorter tokens.
PHONETIC_REPLACEMENTS: list[tuple[str, str]] = [
    (r"DigitalTerraKey", "Digital Terra Key"),
    (r"digitalterrakey\.com", "digital terra key punto com"),
    (r"hello@digitalterrakey\.com", "hello arroba digital terra key punto com"),
    (r"security@digitalterrakey\.com", "security arroba digital terra key punto com"),
    (r"ARCHITECT:v1\.0\.0", "Arquitect versión uno punto cero"),
    (r"ARCHITECT:v4\.0\.0", "Arquitect versión cuatro punto cero"),
    (r"v1\.0\.0–v4\.0\.0", "versión uno punto cero a cuatro punto cero"),
    (r"v1\.0\.0", "versión uno punto cero"),
    (r"v4\.0\.0", "versión cuatro punto cero"),
    (r"\$DTK", "de te ka"),
    (r"\bDTK-W01\b", "de te ka W cero uno"),
    (r"\bDTK\b", "de te ka"),
    (r"\bHMAC-SHA256\b", "H-MAC sha dos cincuenta y seis"),
    (r"\bSHA-256\b", "sha dos cincuenta y seis"),
    (r"\bSHA3-256\b", "sha tres dos cincuenta y seis"),
    (r"\bBLAKE3\b", "Blake tres"),
    (r"\bEd25519\b", "Ed veinticinco cinco diecinueve"),
    (r"\bX25519\b", "X veinticinco cinco diecinueve"),
    (r"\bArgon2id\b", "Argón dos id"),
    (r"\bSLIP-0010\b", "Slip cero cero diez"),
    (r"\bBIP-39\b", "Bip treinta y nueve"),
    (r"\bBIP-32\b", "Bip treinta y dos"),
    (r"\bAES-256-GCM\b", "AES dos cincuenta y seis GCM"),
    (r"\bAES-256\b", "AES dos cincuenta y seis"),
    (r"\bSQLite WAL\b", "SQLite Wal"),
    (r"\bZeroizeOnDrop\b", "Zeroize On Drop"),
    (r"\bWorldGenesis\b", "World Genesis"),
    (r"\bEntropyHealth::Halted\b", "Entropy Health detenido"),
    (r"\bEntropyHealth\b", "Entropy Health"),
    (r"\bENTROPY_HALTED\b", "entropía detenida"),
    (r"\bHTTP 503\b", "HTTP quinientos tres"),
    (r"\bGET/POST\b", "GET y POST"),
    (r"\b0-DB\b", "cero base de datos"),
    (r"\b0-PII\b", "cero datos personales"),
    (r"\b0 PII\b", "cero datos personales"),
    (r"\bPII\b", "datos personales"),
    (r"\bkyc_id_verified\b", "identidad verificada KYC"),
    (r"\bKYC\b", "KYC"),
    (r"\bphysical_only\b", "solo físico"),
    (r"\bis_simulation:\s*true\b", "es simulación igual a verdadero"),
    (r"\bis_simulation\b", "es simulación"),
    (r"\bis_master\s*=\s*true\b", "es maestro igual a verdadero"),
    (r"\bis_master\b", "es maestro"),
    (r"\bresolve_fish_winner\b", "la función resolve fish winner"),
    (r"\bring_stream\.rs\b", "el módulo ring stream"),
    (r"\bevent_hash\b", "hash del evento"),
    (r"\bfish_id\b", "identificador fish"),
    (r"\bactive_fish_count\b", "conteo de peces activos"),
    (r"\bMasterPrecedence\b", "precedencia Master"),
    (r"\bAgePrecedence\b", "precedencia por edad"),
    (r"\bHello@digitalterrakey\.com\b", "hello arroba digital terra key punto com"),
    (r"\bborn_at_ms\b", "marca de nacimiento"),
    (r"\bconsumed_fish\b", "peces absorbidos"),
    (r"\bactive_school_delta\b", "delta de cardumen activo"),
    (r"\bDigitalPulseStream\b", "Digital Pulse Stream"),
    (r"\bdeny_unknown_fields\b", "rechazar campos desconocidos"),
    (r"\bQuadkey u64\b", "Quad Key de sesenta y cuatro bits"),
    (r"\bQuadkey\b", "Quad Key"),
    (r"\bz=30\b", "zoom treinta"),
    (r"\bTwoCharFragment\b", "fragmento de dos caracteres"),
    (r"\bMARITIME_DROP\b", "goteo marítimo"),
    (r"\bBuoyRoot\b", "raíz de boyas"),
    (r"\bUN/LOCODE\b", "código portuario UN Locode"),
    (r"\bMXZLO\b", "Manzanillo MXZLO"),
    (r"\bNOAA CO-OPS\b", "NOAA Co-Ops"),
    (r"\bNOAA NDBC\b", "NOAA NDBC"),
    (r"\bUSGS\b", "servicio geológico USGS"),
    (r"\bGDELT\b", "GDELT"),
    (r"\bDaaS\b", "datos como servicio"),
    (r"\bMCP\b", "eme ce pe"),
    (r"\bWASM\b", "WebAssembly"),
    (r"\brtt_ms\b", "latencia en milisegundos"),
    (r"\bspec_sha256\b", "huella sha dos cincuenta y seis de la especificación"),
    (r"\bFLATLINE\b", "línea plana"),
    (r"\bFADING\b", "atenuándose"),
    (r"\bACTIVE\b", "activo"),
    (r"\bPulseEnd\b", "fin de pulso"),
    (r"\b1\.0 Hz\b", "un hercio"),
    (r"\b1 Hz\b", "un hercio"),
    (r"\b96\.875%\b", "noventa y seis punto ocho por ciento"),
    (r"\b96\.87%\b", "noventa y seis punto ochenta y siete por ciento"),
    (r"\b1,500 km/s\b", "mil quinientos kilómetros por segundo"),
    (r"\b1,000\b", "mil"),
    (r"\b10,000\b", "diez mil"),
    (r"\b128b\b", "ciento veintiocho bits"),
    (r"\b256b\b", "doscientos cincuenta y seis bits"),
    (r"\b384b\b", "trescientos ochenta y cuatro bits"),
    (r"\b512b\b", "quinientos doce bits"),
    (r"→", " hacia "),
    (r"↔", " con "),
    (r"—", ", "),
    (r"–", " a "),
]


def normalize_spanish_tts(text: str) -> str:
    out = text
    for pattern, repl in PHONETIC_REPLACEMENTS:
        out = re.sub(pattern, repl, out)
    # Clean underscores or colons in identifiers so TTS never spells awkward punctuation
    out = re.sub(r"\b([a-z]+)_([a-z0-9_]+)\b", lambda m: m.group(0).replace("_", " "), out)
    out = re.sub(r"\s{2,}", " ", out).strip()
    return out


def ffprobe_duration(path: Path) -> float:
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


def polish_wav_to_mp3(raw_wav: Path, out_mp3: Path, atempo: float = 1.0) -> float:
    """Trim leading/trailing silence safely, match calm broadcast warmth, encode 48kHz MP3."""
    filters = [
        # Trim trailing silence cleanly via double reverse, then slight leading trim
        "areverse",
        "silenceremove=start_periods=1:start_threshold=-46dB:start_duration=0.03",
        "areverse",
        "silenceremove=start_periods=1:start_threshold=-46dB:start_duration=0.02",
        "highpass=f=75",
        "equalizer=f=210:t=q:w=1.2:g=1.2",
        "equalizer=f=5500:t=q:w=1.5:g=-1.2",
    ]
    if abs(atempo - 1.0) > 0.008:
        clamped = max(0.86, min(1.16, atempo))
        filters.append(f"atempo={clamped:.4f}")
    filters.append("loudnorm=I=-16:TP=-1.5:LRA=8")
    filters.append("afade=t=in:d=0.012")

    cmd = [
        "ffmpeg",
        "-y",
        "-v",
        "error",
        "-i",
        str(raw_wav),
        "-af",
        ",".join(filters),
        "-ar",
        "48000",
        "-ac",
        "1",
        "-b:a",
        "192k",
        str(out_mp3),
    ]
    subprocess.run(cmd, check=True)
    return ffprobe_duration(out_mp3)


def compute_schedule(narration: dict[str, Any], durations: dict[str, float]) -> dict[str, Any]:
    fps = int(narration.get("fps", 30))
    target_sec = narration.get("targetDurationSec")
    scenes_in = narration["scenes"]
    total_speech = sum(durations.values())
    num_scenes = len(scenes_in)
    num_beats = sum(len(sc["beats"]) for sc in scenes_in)
    num_inter_beat = max(0, num_beats - num_scenes)
    num_inter_scene = max(0, num_scenes - 1)

    is_short = str(narration.get("format", "")).startswith("short") or (num_scenes <= 4 and total_speech < 75.0)
    intro_pad = 0.45 if is_short else 1.15
    inter_beat_pad = 0.30 if is_short else 0.44
    inter_scene_pad = 0.50 if is_short else 0.90
    outro_pad = 1.10 if is_short else 3.20

    base_pauses = (
        intro_pad
        + outro_pad
        + num_inter_beat * inter_beat_pad
        + num_inter_scene * inter_scene_pad
    )

    if target_sec is not None:
        target_sec = float(target_sec)
        delta = target_sec - (total_speech + base_pauses)
        if abs(delta) > 0.05:
            weight_sum = (num_inter_beat * 1.0) + (num_inter_scene * 2.0) + 3.0
            unit = delta / max(1.0, weight_sum)
            inter_beat_pad = max(0.18, min(0.85, inter_beat_pad + unit * 1.0))
            inter_scene_pad = max(0.45, min(1.50, inter_scene_pad + unit * 2.0))
            outro_pad = max(1.2, min(5.0, outro_pad + unit * 2.5))
            intro_pad = max(0.4, min(1.8, intro_pad + unit * 0.5))

    cursor_sec = intro_pad
    beats_out: dict[str, dict[str, Any]] = {}
    scenes_out: list[dict[str, Any]] = []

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
            b_dur_frames = max(24, int(math.ceil(dur * fps)))
            b_end_frame = b_start_frame + b_dur_frames
            beats_out[bid] = {
                "id": bid,
                "sceneId": sc["id"],
                "text": b["text"],
                "footerLabel": b["footerLabel"],
                "footerValue": b["footerValue"],
                "sfx": b.get("sfx", "ocean_ping"),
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
            if target_sec is not None and abs(scene_end_sec - target_sec) <= 1.8:
                scene_end_sec = target_sec
            scene_end_frame = int(round(scene_end_sec * fps))

        scenes_out.append(
            {
                "id": sc["id"],
                "index": s_idx,
                "layerTag": sc["layerTag"],
                "title": sc["title"],
                "accent": sc["accent"],
                "depth": sc.get("depth", 0.3),
                "transitionOut": sc.get("transitionOut", "none"),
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
    out = {
        "brand": narration.get("brand", "DigitalTerraKey"),
        "ticker": narration.get("ticker", "$DTK"),
        "domain": narration.get("domain", "digitalterrakey.com"),
        "architectVersion": narration.get("architectVersion", "ARCHITECT:v1.0.0"),
        "voice": VOICE_LABEL,
        "fps": fps,
        "totalFrames": total_frames,
        "totalSeconds": total_seconds,
        "totalSpeechSeconds": round(total_speech, 4),
        "scenes": scenes_out,
        "beats": beats_out,
    }
    if "shortId" in narration:
        out["shortId"] = narration["shortId"]
    if "episode" in narration:
        out["episode"] = narration["episode"]
    return out


def write_ts(timeline: dict[str, Any], timeline_ts: Path, tokens_import: str) -> None:
    timeline_ts.parent.mkdir(parents=True, exist_ok=True)
    payload = json.dumps(timeline, ensure_ascii=False, indent=2)
    ts = f"""// AUTO-GENERATED by video/scripts/qwen_voice_engine.py — do not edit manually.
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
  episode?: string;
  shortId?: string;
  fps: number;
  totalFrames: number;
  totalSeconds: number;
  totalSpeechSeconds: number;
  scenes: SceneTiming[];
  beats: Record<string, BeatTiming>;
}}

export const TIMELINE: VideoTimeline = {payload};
"""
    timeline_ts.write_text(ts, encoding="utf-8")


def synthesize_batch_qwen(
    model: Any,
    beats: list[dict[str, Any]],
    beats_dir: Path,
    ref_audio: str,
    ref_text: str,
    batch_size: int = 8,
    force: bool = False,
) -> dict[str, Path]:
    """Synthesize beat raw WAVs cleanly in batches using cached model & reference voice."""
    rel_tag = beats_dir.parent.relative_to(VIDEO_DIR / "public" / "audio")
    raw_dir = VIDEO_DIR / "scratch_tts_raw" / rel_tag
    raw_dir.mkdir(parents=True, exist_ok=True)
    beats_dir.mkdir(parents=True, exist_ok=True)

    raw_paths: dict[str, Path] = {}
    pending: list[dict[str, Any]] = []
    for b in beats:
        bid = b["id"]
        rp = raw_dir / f"{bid}.wav"
        raw_paths[bid] = rp
        if force or not rp.is_file() or rp.stat().st_size < 1000:
            pending.append(b)

    if not pending:
        return raw_paths

    # Sort pending by text length to minimize padding overhead inside batch_generate
    pending_sorted = sorted(pending, key=lambda x: len(x["text"]))
    sr = model.sample_rate

    for i in range(0, len(pending_sorted), batch_size):
        chunk = pending_sorted[i : i + batch_size]
        texts = [normalize_spanish_tts(b["text"]) for b in chunk]
        max_len = max(len(t.split()) for t in texts)
        # Safe upper bound (~12.5 tokens/sec, ~0.48s/word => ~7 tokens/word + buffer)
        max_tokens = min(2000, max(160, int(max_len * 11 + 80)))
        t0 = time.time()
        results = list(
            model.batch_generate(
                texts=texts,
                ref_audio=ref_audio,
                ref_text=ref_text,
                lang_code="spanish",
                max_tokens=max_tokens,
            )
        )
        for r in results:
            idx = getattr(r, "sequence_idx", 0)
            b = chunk[idx]
            rp = raw_paths[b["id"]]
            audio_np = np.array(r.audio, dtype=np.float32)
            sf.write(str(rp), audio_np, sr)
        dt = time.time() - t0
        tot_s = sum(len(np.array(r.audio)) / sr for r in results)
        print(
            f"[QWEN-TTS] Batch {i + 1}-{min(i + len(chunk), len(pending_sorted))}/{len(pending_sorted)}: "
            f"{tot_s:.1f}s audio in {dt:.1f}s ({tot_s / max(dt, 0.01):.2f}x RT)",
            flush=True,
        )
    return raw_paths


def process_project(
    model: Any,
    narration_path: Path,
    audio_dir: Path,
    timeline_ts: Path | None,
    tokens_import: str,
    ref_audio: str,
    ref_text: str,
    batch_size: int,
    force: bool,
    master_soundscape: bool,
    episode_flag: str | None = None,
) -> dict[str, Any]:
    narration = json.loads(narration_path.read_text(encoding="utf-8"))
    beats = [b for sc in narration["scenes"] for b in sc["beats"]]
    beats_dir = audio_dir / "beats"

    t0 = time.time()
    raw_paths = synthesize_batch_qwen(
        model, beats, beats_dir, ref_audio, ref_text, batch_size=batch_size, force=force
    )

    # First pass polish at 1.0x
    durations: dict[str, float] = {}
    for b in beats:
        bid = b["id"]
        mp3 = beats_dir / f"{bid}.mp3"
        if force or not mp3.is_file() or mp3.stat().st_size < 1000:
            durations[bid] = polish_wav_to_mp3(raw_paths[bid], mp3, atempo=1.0)
        else:
            durations[bid] = ffprobe_duration(mp3)

    # Calibrate atempo gently only if targetDurationSec is set and speech falls outside comfortable window
    target_sec = narration.get("targetDurationSec")
    if target_sec is not None:
        target_sec = float(target_sec)
        num_scenes = len(narration["scenes"])
        num_beats = len(beats)
        is_short = str(narration.get("format", "")).startswith("short") or (
            num_scenes <= 4 and sum(durations.values()) < 75.0
        )
        # Estimate comfortable pause envelope
        min_pauses = 0.4 + (1.2 if is_short else 2.2) + max(0, num_beats - num_scenes) * 0.19 + max(0, num_scenes - 1) * 0.48
        max_pauses = 1.6 + (2.5 if is_short else 5.0) + max(0, num_beats - num_scenes) * 0.80 + max(0, num_scenes - 1) * 1.45
        desired_speech_min = target_sec - max_pauses
        desired_speech_max = target_sec - min_pauses
        total_sp = sum(durations.values())

        if total_sp < desired_speech_min or total_sp > desired_speech_max:
            goal_sp = (desired_speech_min + desired_speech_max) / 2.0
            atempo = max(0.88, min(1.15, total_sp / max(1.0, goal_sp)))
            if abs(atempo - 1.0) > 0.015:
                print(
                    f"[CALIBRATE] {narration_path.name}: raw={total_sp:.2f}s vs window "
                    f"[{desired_speech_min:.1f}s, {desired_speech_max:.1f}s] -> atempo={atempo:.4f}",
                    flush=True,
                )
                for b in beats:
                    bid = b["id"]
                    mp3 = beats_dir / f"{bid}.mp3"
                    durations[bid] = polish_wav_to_mp3(raw_paths[bid], mp3, atempo=atempo)

    timeline = compute_schedule(narration, durations)
    timeline_json = audio_dir / "timeline.json"
    timeline_json.parent.mkdir(parents=True, exist_ok=True)
    timeline_json.write_text(json.dumps(timeline, ensure_ascii=False, indent=2), encoding="utf-8")
    if timeline_ts is not None:
        write_ts(timeline, timeline_ts, tokens_import)

    # Also update voice label in narration.json cleanly
    if narration.get("voice") != VOICE_LABEL:
        narration["voice"] = VOICE_LABEL
        narration_path.write_text(json.dumps(narration, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")

    print(
        f"[PROJECT] {narration_path}: total={timeline['totalSeconds']:.2f}s "
        f"(speech={timeline['totalSpeechSeconds']:.2f}s, {len(beats)} beats) in {time.time() - t0:.1f}s",
        flush=True,
    )

    if master_soundscape:
        sc_script = Path(__file__).resolve().parent / "generate_soundscape.py"
        if episode_flag:
            cmd = [sys.executable, str(sc_script), "--episode", episode_flag]
            subprocess.run(cmd, check=True)
        elif (narration_path.parent.name == "script"):
            cmd = [sys.executable, str(sc_script)]
            subprocess.run(cmd, check=True)

    return timeline


def resolve_episode_paths(ep: str | None) -> tuple[Path, Path, Path, str]:
    if not ep:
        return (
            VIDEO_DIR / "script" / "narration.json",
            VIDEO_DIR / "public" / "audio",
            VIDEO_DIR / "src" / "timeline.generated.ts",
            "./tokens",
        )
    return (
        VIDEO_DIR / "script" / ep / "narration.json",
        VIDEO_DIR / "public" / "audio" / ep,
        VIDEO_DIR / "src" / "series" / ep / "timeline.generated.ts",
        "../../tokens",
    )


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--episode", nargs="*", default=None, help="Episodes: main, ep01, ep02, ep03, ep04")
    parser.add_argument("--shorts-glob", default=None, help="Glob under video/script/ for short JSON files")
    parser.add_argument("--ref-audio", default=str(DEFAULT_REF_AUDIO))
    parser.add_argument("--ref-text", default=DEFAULT_REF_TEXT)
    parser.add_argument("--model", default=DEFAULT_MODEL)
    parser.add_argument("--batch-size", type=int, default=8)
    parser.add_argument("--force", action="store_true")
    parser.add_argument("--master", action="store_true", help="Also run generate_soundscape.py for episodes")
    args = parser.parse_args()

    from mlx_audio.tts.utils import load_model

    print(f"[MODEL] Loading {args.model}...", flush=True)
    t0 = time.time()
    model = load_model(args.model)
    print(f"[MODEL] Ready in {time.time() - t0:.2f}s (sr={model.sample_rate})", flush=True)

    if args.episode is not None:
        targets = args.episode if args.episode else ["main"]
        for ep in targets:
            ep_flag = None if ep == "main" else ep
            nar_path, aud_dir, ts_path, tok_imp = resolve_episode_paths(ep_flag)
            process_project(
                model=model,
                narration_path=nar_path,
                audio_dir=aud_dir,
                timeline_ts=ts_path,
                tokens_import=tok_imp,
                ref_audio=args.ref_audio,
                ref_text=args.ref_text,
                batch_size=args.batch_size,
                force=args.force,
                master_soundscape=args.master,
                episode_flag=ep_flag,
            )

    if args.shorts_glob:
        import glob
        import concurrent.futures

        files = sorted(Path(p) for p in glob.glob(str(VIDEO_DIR / args.shorts_glob)))
        if not files:
            print(f"ERROR: No files matched {VIDEO_DIR / args.shorts_glob}", file=sys.stderr)
            return 1

        # Pool ALL pending beats across Shorts for high-throughput sorted batch synthesis
        pooled_items: list[tuple[Path, str, dict[str, Any]]] = []
        raw_root = VIDEO_DIR / "scratch_tts_raw" / "shorts"
        sr = model.sample_rate
        for nar_path in files:
            short_id = nar_path.stem
            nar = json.loads(nar_path.read_text(encoding="utf-8"))
            for sc in nar["scenes"]:
                for b in sc["beats"]:
                    rp = raw_root / short_id / f"{b['id']}.wav"
                    rp.parent.mkdir(parents=True, exist_ok=True)
                    if args.force or not rp.is_file() or rp.stat().st_size < 1000:
                        pooled_items.append((rp, short_id, b))

        pooled_items.sort(key=lambda x: len(x[2]["text"]))
        if pooled_items:
            print(
                f"[POOL] Synthesizing {len(pooled_items)} beats across {len(files)} Shorts "
                f"(batch_size={args.batch_size})...",
                flush=True,
            )
            for i in range(0, len(pooled_items), args.batch_size):
                chunk = pooled_items[i : i + args.batch_size]
                texts = [normalize_spanish_tts(item[2]["text"]) for item in chunk]
                max_len = max(len(t.split()) for t in texts)
                max_tokens = min(1400, max(150, int(max_len * 11 + 70)))
                t_b = time.time()
                results = list(
                    model.batch_generate(
                        texts=texts,
                        ref_audio=args.ref_audio,
                        ref_text=args.ref_text,
                        lang_code="spanish",
                        max_tokens=max_tokens,
                    )
                )
                for r in results:
                    idx = getattr(r, "sequence_idx", 0)
                    rp = chunk[idx][0]
                    sf.write(str(rp), np.array(r.audio, dtype=np.float32), sr)
                dt = time.time() - t_b
                tot_s = sum(len(np.array(r.audio)) / sr for r in results)
                print(
                    f"[POOL] {i + 1}-{min(i + len(chunk), len(pooled_items))}/{len(pooled_items)}: "
                    f"{tot_s:.1f}s audio in {dt:.1f}s ({tot_s / max(dt, 0.01):.2f}x RT)",
                    flush=True,
                )

        # Parallel FFmpeg polish + timeline generation for every Short
        def finalize_short(nar_path: Path) -> str:
            short_id = nar_path.stem
            nar = json.loads(nar_path.read_text(encoding="utf-8"))
            aud_dir = VIDEO_DIR / "public" / "audio" / "shorts" / short_id
            beats_dir = aud_dir / "beats"
            beats_dir.mkdir(parents=True, exist_ok=True)
            beats = [b for sc in nar["scenes"] for b in sc["beats"]]
            durations: dict[str, float] = {}
            for b in beats:
                bid = b["id"]
                rp = raw_root / short_id / f"{bid}.wav"
                mp3 = beats_dir / f"{bid}.mp3"
                if args.force or not mp3.is_file() or mp3.stat().st_size < 1000:
                    durations[bid] = polish_wav_to_mp3(rp, mp3, atempo=1.0)
                else:
                    durations[bid] = ffprobe_duration(mp3)
            tl = compute_schedule(nar, durations)
            (aud_dir / "timeline.json").write_text(
                json.dumps(tl, ensure_ascii=False, indent=2),
                encoding="utf-8",
            )
            return f"{short_id}: {tl['totalSeconds']:.2f}s"

        with concurrent.futures.ThreadPoolExecutor(max_workers=6) as ex:
            for msg in ex.map(finalize_short, files):
                print("[TIMELINE]", msg, flush=True)

    return 0


if __name__ == "__main__":
    sys.exit(main())
