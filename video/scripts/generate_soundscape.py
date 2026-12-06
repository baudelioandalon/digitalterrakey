#!/usr/bin/env python3
"""Synthesize mastered voice + oceanic ambient-tech soundtrack + SFX via FFmpeg."""

from __future__ import annotations

import argparse
import array
import json
import math
import subprocess
import sys
import wave
from pathlib import Path

VIDEO_DIR = Path(__file__).resolve().parent.parent
AUDIO_DIR = VIDEO_DIR / "public" / "audio"
BEATS_DIR = AUDIO_DIR / "beats"
TIMELINE_JSON = AUDIO_DIR / "timeline.json"
VOICE_STEM = AUDIO_DIR / "voice_stem.wav"
MUSIC_STEM = AUDIO_DIR / "music_stem.wav"
SFX_STEM = AUDIO_DIR / "sfx_stem.wav"
MASTER_WAV = AUDIO_DIR / "master_audio.wav"

SR = 48000


def configure_paths(episode: str | None) -> None:
    global AUDIO_DIR, BEATS_DIR, TIMELINE_JSON, VOICE_STEM, MUSIC_STEM, SFX_STEM, MASTER_WAV
    AUDIO_DIR = (
        VIDEO_DIR / "public" / "audio" / episode
        if episode
        else VIDEO_DIR / "public" / "audio"
    )
    BEATS_DIR = AUDIO_DIR / "beats"
    TIMELINE_JSON = AUDIO_DIR / "timeline.json"
    VOICE_STEM = AUDIO_DIR / "voice_stem.wav"
    MUSIC_STEM = AUDIO_DIR / "music_stem.wav"
    SFX_STEM = AUDIO_DIR / "sfx_stem.wav"
    MASTER_WAV = AUDIO_DIR / "master_audio.wav"


def write_stereo_wav(path: Path, left: array.array, right: array.array) -> None:
    n = len(left)
    interleaved = array.array("h", [0] * (n * 2))
    for i in range(n):
        lv = left[i]
        rv = right[i]
        if lv > 0.99:
            lv = 0.99
        elif lv < -0.99:
            lv = -0.99
        if rv > 0.99:
            rv = 0.99
        elif rv < -0.99:
            rv = -0.99
        interleaved[i * 2] = int(lv * 32767.0)
        interleaved[i * 2 + 1] = int(rv * 32767.0)
    with wave.open(str(path), "wb") as wf:
        wf.setnchannels(2)
        wf.setsampwidth(2)
        wf.setframerate(SR)
        wf.writeframes(interleaved.tobytes())


def decode_mp3_mono_f32(path: Path) -> array.array:
    cmd = [
        "ffmpeg",
        "-v",
        "error",
        "-i",
        str(path),
        "-ac",
        "1",
        "-ar",
        str(SR),
        "-f",
        "f32le",
        "pipe:1",
    ]
    proc = subprocess.run(cmd, capture_output=True, check=True)
    buf = array.array("f")
    buf.frombytes(proc.stdout)
    return buf


def build_voice_stem(timeline: dict, total_samples: int) -> None:
    left = array.array("f", [0.0] * total_samples)
    right = array.array("f", [0.0] * total_samples)
    for sc in timeline["scenes"]:
        for bid in sc["beatIds"]:
            b = timeline["beats"][bid]
            mp3 = BEATS_DIR / f"{bid}.mp3"
            samples = decode_mp3_mono_f32(mp3)
            offset = int(round(b["startSec"] * SR))
            limit = min(len(samples), total_samples - offset)
            for i in range(limit):
                v = samples[i]
                left[offset + i] += v
                right[offset + i] += v
    write_stereo_wav(VOICE_STEM, left, right)
    print(f"[AUDIO] Built {VOICE_STEM.name} ({total_samples / SR:.2f}s)")


def add_tone(
    left: array.array,
    right: array.array,
    start_sec: float,
    dur_sec: float,
    f0: float,
    f1: float,
    amp: float,
    pan: float = 0.0,
    decay: float = 4.0,
) -> None:
    n = len(left)
    s0 = int(round(start_sec * SR))
    count = int(round(dur_sec * SR))
    l_gain = amp * math.sqrt(0.5 * (1.0 - pan))
    r_gain = amp * math.sqrt(0.5 * (1.0 + pan))
    phase = 0.0
    two_pi = 2.0 * math.pi
    for i in range(count):
        idx = s0 + i
        if idx < 0 or idx >= n:
            continue
        u = i / max(1, count)
        freq = f0 + (f1 - f0) * u
        phase += two_pi * freq / SR
        attack = min(1.0, i / max(1.0, 0.012 * SR))
        env = attack * math.exp(-decay * u) * (1.0 - u)
        val = math.sin(phase) * env
        left[idx] += val * l_gain
        right[idx] += val * r_gain


def add_filtered_whoosh(
    left: array.array,
    right: array.array,
    start_sec: float,
    dur_sec: float,
    amp: float,
) -> None:
    n = len(left)
    s0 = int(round(start_sec * SR))
    count = int(round(dur_sec * SR))
    two_pi = 2.0 * math.pi
    p1 = 0.0
    p2 = 0.0
    for i in range(count):
        idx = s0 + i
        if idx < 0 or idx >= n:
            continue
        u = i / max(1, count)
        env = math.sin(math.pi * u) ** 2
        f_base = 110.0 + 260.0 * math.sin(math.pi * u)
        p1 += two_pi * f_base / SR
        p2 += two_pi * (f_base * 1.498) / SR
        sig = (0.65 * math.sin(p1) + 0.35 * math.sin(p2)) * env * amp
        left[idx] += sig * (0.85 + 0.15 * math.cos(two_pi * u))
        right[idx] += sig * (0.85 - 0.15 * math.cos(two_pi * u))


def build_sfx_stem(timeline: dict, total_samples: int) -> None:
    left = array.array("f", [0.0] * total_samples)
    right = array.array("f", [0.0] * total_samples)

    # Scene transitions
    for sc in timeline["scenes"][:-1]:
        t_end = sc["endSec"] - 0.55
        add_filtered_whoosh(left, right, t_end, 1.05, 0.22)
        if sc["transitionOut"] == "submarine-dive":
            add_tone(left, right, sc["endSec"] - 0.25, 1.8, 660.0, 620.0, 0.28, 0.0, 2.2)

    for sc in timeline["scenes"]:
        for bid in sc["beatIds"]:
            b = timeline["beats"][bid]
            t0 = b["startSec"]
            dur = b["audioDurationSec"]
            sfx = b["sfx"]

            if sfx == "glitch_lock":
                add_tone(left, right, t0 + 0.2, 0.22, 420.0, 140.0, 0.20, -0.2, 5.0)
            elif sfx == "heartbeat_bloom":
                add_tone(left, right, t0 + 0.3, 0.22, 62.0, 42.0, 0.42, 0.0, 6.0)
                add_tone(left, right, t0 + 0.52, 0.24, 54.0, 38.0, 0.32, 0.0, 6.5)
                add_tone(left, right, t0 + 1.0, 1.2, 587.33, 587.33, 0.14, 0.2, 2.5)
            elif sfx == "layer_chime":
                for k, freq in enumerate([293.66, 349.23, 440.0, 587.33]):
                    add_tone(left, right, t0 + 0.4 + k * 0.55, 0.7, freq, freq, 0.12, -0.3 + 0.2 * k, 3.0)
            elif sfx in ("ocean_ping", "sonar_deep"):
                base = 740.0 if sfx == "ocean_ping" else 587.33
                add_tone(left, right, t0 + 0.15, 1.5, base, base * 0.985, 0.22, 0.15, 2.2)
            elif sfx == "foghorn_soft":
                add_tone(left, right, t0 + 0.25, 1.6, 110.0, 108.0, 0.22, -0.2, 1.8)
                add_tone(left, right, t0 + 0.25, 1.6, 220.0, 216.0, 0.10, 0.2, 2.0)
            elif sfx == "shield_chime":
                add_tone(left, right, t0 + 0.2, 0.8, 523.25, 659.25, 0.16, 0.0, 3.2)
            elif sfx == "bio_absorb":
                add_tone(left, right, t0 + dur * 0.48, 0.9, 260.0, 520.0, 0.20, 0.0, 2.5)
                add_tone(left, right, t0 + dur * 0.52, 0.7, 390.0, 780.0, 0.12, 0.25, 3.0)
            elif sfx == "heart_fade":
                # Fading cardiac monitor pulses slowing into a soft tender flatline
                pulses = [
                    (0.8, 0.20),
                    (2.4, 0.17),
                    (4.4, 0.14),
                    (6.8, 0.10),
                    (9.5, 0.07),
                ]
                for dt, amp in pulses:
                    if dt < dur - 2.5:
                        add_tone(left, right, t0 + dt, 0.14, 880.0, 880.0, amp, 0.0, 5.0)
                        add_tone(left, right, t0 + dt, 0.20, 58.0, 42.0, amp * 1.4, 0.0, 6.0)
                flat_start = t0 + max(5.2, dur * 0.62)
                add_tone(left, right, flat_start, 3.2, 440.0, 440.0, 0.08, 0.0, 1.2)
            elif sfx in ("radar_stamp", "daas_sweep", "dtk_settle"):
                add_tone(left, right, t0 + 0.3, 0.45, 780.0, 1040.0, 0.15, 0.2, 4.0)
            elif sfx in ("data_stream", "api_connect", "economy_flow"):
                for k, freq in enumerate([440.0, 587.33, 659.25]):
                    add_tone(left, right, t0 + 0.2 + k * 0.16, 0.45, freq, freq, 0.12, -0.2 + 0.2 * k, 3.8)
            elif sfx == "symbiont_harmony":
                # Dual complementary marine harmonic chords + delicate symbiont sparkles
                for k, (freq, pan) in enumerate([(293.66, -0.35), (440.0, -0.15), (329.63, 0.35), (493.88, 0.15), (587.33, 0.0)]):
                    add_tone(left, right, t0 + 0.35 + k * 0.32, 1.1, freq, freq, 0.11, pan, 2.4)
            elif sfx == "laser_cut":
                add_tone(left, right, t0 + dur * 0.36, 0.65, 1680.0, 620.0, 0.20, 0.0, 3.2)
                add_tone(left, right, t0 + dur * 0.46, 0.85, 880.0, 880.0, 0.14, 0.2, 2.8)
            elif sfx == "ping_ripple":
                for k in range(3):
                    add_tone(left, right, t0 + 0.3 + k * 0.65, 0.55, 620.0 + k * 90.0, 580.0 + k * 90.0, 0.13, -0.25 + 0.25 * k, 3.5)
            elif sfx == "kraken_hit":
                add_tone(left, right, t0 + 0.4, 1.3, 72.0, 40.0, 0.36, 0.0, 2.2)
                add_tone(left, right, t0 + 0.45, 0.55, 310.0, 220.0, 0.16, -0.2, 3.5)
            elif sfx in ("core_ignite", "dual_split", "chain_lock"):
                add_tone(left, right, t0 + 0.2, 1.1, 146.83, 293.66, 0.20, 0.0, 2.4)
                add_tone(left, right, t0 + 0.45, 0.9, 587.33, 587.33, 0.13, 0.25, 2.8)
            elif sfx in ("wave_1hz", "forge_tick"):
                sec_start = math.ceil(t0)
                sec_end = int(t0 + dur)
                for s in range(sec_start, min(sec_end, sec_start + 8)):
                    add_tone(left, right, float(s), 0.18, 66.0, 46.0, 0.24, 0.0, 6.0)
                    add_tone(left, right, float(s), 0.10, 1174.66, 1174.66, 0.08, 0.0, 8.0)
            elif sfx == "zoom_step":
                for k, freq in enumerate([293.66, 392.0, 523.25, 698.46]):
                    add_tone(left, right, t0 + 0.6 + k * (dur * 0.20), 0.55, freq, freq * 1.06, 0.14, 0.0, 3.0)
            elif sfx in ("vault_lock", "audit_checks"):
                for k in range(3):
                    add_tone(left, right, t0 + 0.5 + k * 0.85, 0.35, 587.33 + k * 147.0, 587.33 + k * 147.0, 0.12, 0.0, 4.0)
            elif sfx in ("bloom_cards", "share_ping", "market_chime"):
                for k, freq in enumerate([587.33, 880.0, 1174.66, 1318.51]):
                    add_tone(left, right, t0 + 0.45 + k * 0.22, 0.9, freq, freq, 0.12, -0.35 + 0.23 * k, 2.6)
            elif sfx == "stats_chart":
                # 6 rising crystalline harmonic pings aligned with the 6 probability distributions
                for k, freq in enumerate([392.00, 440.00, 523.25, 587.33, 659.25, 783.99]):
                    add_tone(left, right, t0 + dur * (0.20 + k * 0.125), 0.55, freq, freq, 0.11, -0.30 + k * 0.12, 3.2)
            elif sfx == "finale_chord":
                for freq, pan in [(146.83, 0.0), (220.0, -0.25), (293.66, 0.25), (369.99, -0.15), (440.0, 0.15), (587.33, 0.0)]:
                    add_tone(left, right, t0 + dur * 0.55, 5.5, freq, freq, 0.11, pan, 0.85)

    write_stereo_wav(SFX_STEM, left, right)
    print(f"[AUDIO] Built {SFX_STEM.name}")


def build_music_stem(timeline: dict, total_samples: int) -> None:
    """Procedural warm D-Dorian oceanic ambient-tech soundtrack."""
    left = array.array("f", [0.0] * total_samples)
    right = array.array("f", [0.0] * total_samples)

    # Chord progression per scene (Hz): D Dorian evolving to radiant D Major at finale
    scene_chords = [
        (73.42, 146.83, 220.00, 261.63, 329.63),  # Scene 1: Dm9 (mysterious & grand)
        (65.41, 130.81, 196.00, 246.94, 293.66),  # Scene 2: Cmaj9 (oceanic & biological)
        (87.31, 174.61, 220.00, 293.66, 329.63),  # Scene 3: Fmaj13 (digital momentum)
        (73.42, 146.83, 220.00, 293.66, 349.23),  # Scene 4: Dm7 (Core 1 Hz precision)
        (82.41, 164.81, 246.94, 293.66, 392.00),  # Scene 5: Em9 (3D Matrix depths wonder)
        (73.42, 146.83, 220.00, 293.66, 369.99),  # Scene 6: Dmaj9 (inspiring resolution)
    ]

    scenes = timeline["scenes"]
    death_beat = next(
        (b for b in timeline["beats"].values() if b.get("sfx") == "heart_fade"),
        None,
    )
    death_start = death_beat["startSec"] if death_beat else -1.0
    death_end = death_beat["endSec"] if death_beat else -1.0
    hb_scene = scenes[min(3, len(scenes) - 1)]
    s4_start = hb_scene["startSec"]
    s4_end = hb_scene["endSec"]
    s6_start = scenes[-1]["startSec"]
    total_sec = total_samples / SR

    # Phase accumulators for smooth zero-click harmonic pads
    phases_l = [0.0] * 5
    phases_r = [0.0] * 5
    arp_phase = 0.0
    two_pi = 2.0 * math.pi
    arp_notes = [293.66, 349.23, 440.00, 523.25, 587.33, 440.00, 392.00, 329.63]

    # Process in small 256-sample blocks for speed while keeping sample-smooth envelopes
    block = 256
    for b_start in range(0, total_samples, block):
        b_end = min(total_samples, b_start + block)
        t_mid = (b_start + 0.5 * (b_end - b_start)) / SR

        # Locate active scene + smooth crossfade across scene transitions (2.5s)
        sc_idx = 0
        for idx, sc in enumerate(scenes):
            if t_mid >= sc["startSec"]:
                sc_idx = idx
        chord = list(scene_chords[sc_idx % len(scene_chords)])
        if sc_idx > 0:
            fade = (t_mid - scenes[sc_idx]["startSec"]) / 2.5
            if 0.0 <= fade < 1.0:
                prev_chord = scene_chords[(sc_idx - 1) % len(scene_chords)]
                for k in range(5):
                    chord[k] = prev_chord[k] * (1.0 - fade) + chord[k] * fade

        # Ocean wave breathing LFO
        swell = 0.72 + 0.28 * math.sin(two_pi * 0.11 * t_mid)
        # Intimate hush during DigitalPulseStream fade beat
        in_death = death_start <= t_mid <= death_end
        upper_scale = 0.22 if in_death else 1.0
        # Gentle intro & outro global envelope
        global_env = min(1.0, t_mid / 2.2) * min(1.0, max(0.0, (total_sec - t_mid) / 3.2))

        # Subtle arpeggio in Scenes 3, 4, 5
        arp_active = 1.0 if (sc_idx in (2, 3, 4) and not in_death) else 0.0
        arp_step = int(t_mid * 2.0) % len(arp_notes)
        arp_freq = arp_notes[arp_step]
        arp_sub = (t_mid * 2.0) % 1.0
        arp_env = math.exp(-5.5 * arp_sub) * 0.045 * arp_active

        # Subtle 1.0 Hz sub-heartbeat in Scene 4 & Scene 6
        hb_active = 1.0 if (s4_start <= t_mid <= s4_end or t_mid >= s6_start) else 0.0

        weights = (0.30, 0.24, 0.16 * upper_scale, 0.11 * upper_scale, 0.08 * upper_scale)
        detune = (0.0, 0.18, -0.24, 0.31, -0.29)

        for i in range(b_start, b_end):
            t = i / SR
            sl = 0.0
            sr = 0.0
            for k in range(5):
                fl = chord[k] + detune[k]
                fr = chord[k] - detune[k]
                phases_l[k] += two_pi * fl / SR
                phases_r[k] += two_pi * fr / SR
                w = weights[k]
                sl += math.sin(phases_l[k]) * w
                sr += math.sin(phases_r[k]) * w

            arp_phase += two_pi * arp_freq / SR
            arp_v = math.sin(arp_phase) * arp_env
            sl += arp_v * 0.85
            sr += arp_v * 1.15

            if hb_active > 0.0:
                frac = t - math.floor(t)
                if frac < 0.22:
                    hb = math.sin(two_pi * (58.0 - 18.0 * (frac / 0.22)) * frac) * math.exp(-16.0 * frac) * 0.14
                    sl += hb
                    sr += hb

            gain = 0.42 * swell * global_env
            left[i] = sl * gain
            right[i] = sr * gain

    write_stereo_wav(MUSIC_STEM, left, right)
    print(f"[AUDIO] Built {MUSIC_STEM.name} ({total_sec:.2f}s)")


def master_mix() -> None:
    # Voice triggers sidechain ducking on music, then summed with SFX and loudnormed to -14 LUFS
    fc = (
        "[0:a]asplit=2[v_main][v_sc];"
        "[1:a]lowpass=f=4200,volume=0.34[m_warm];"
        "[m_warm][v_sc]sidechaincompress=threshold=0.014:ratio=5.5:attack=25:release=360:makeup=1.0[m_duck];"
        "[2:a]volume=0.34[sfx];"
        "[v_main][m_duck][sfx]amix=inputs=3:duration=longest:normalize=0,"
        "loudnorm=I=-14:TP=-1.5:LRA=11[out]"
    )
    cmd = [
        "ffmpeg",
        "-y",
        "-v",
        "error",
        "-i",
        str(VOICE_STEM),
        "-i",
        str(MUSIC_STEM),
        "-i",
        str(SFX_STEM),
        "-filter_complex",
        fc,
        "-map",
        "[out]",
        "-ar",
        str(SR),
        "-ac",
        "2",
        "-c:a",
        "pcm_s16le",
        str(MASTER_WAV),
    ]
    subprocess.run(cmd, check=True)
    print(f"[AUDIO] Mastered {MASTER_WAV} (-14 LUFS + sidechain ducking)")


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--episode", default=None)
    args = parser.parse_args()
    configure_paths(args.episode)

    timeline = json.loads(TIMELINE_JSON.read_text(encoding="utf-8"))
    total_samples = int(round(timeline["totalSeconds"] * SR))
    build_voice_stem(timeline, total_samples)
    build_sfx_stem(timeline, total_samples)
    build_music_stem(timeline, total_samples)
    master_mix()
    return 0


if __name__ == "__main__":
    sys.exit(main())
