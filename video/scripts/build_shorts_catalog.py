#!/usr/bin/env python3
"""Assemble all 85 DigitalTerraKey YouTube Shorts JSON scripts, visual catalog, and YouTube CSV manifest."""

from __future__ import annotations

import csv
import json
from pathlib import Path

from shorts_scripts_part1 import ACTS_I_TO_IV
from shorts_scripts_part2 import ACTS_V_TO_VII

VIDEO_DIR = Path(__file__).resolve().parent.parent
SHORTS_SCRIPT_DIR = VIDEO_DIR / "script" / "shorts"
SHORTS_PUBLIC_DIR = VIDEO_DIR / "public" / "shorts"
SHORTS_OUT_DIR = VIDEO_DIR / "out" / "shorts"


def pick_sfx(visual_kind: str, beat_idx: int) -> str:
    if beat_idx == 0:
        if visual_kind in ("prng-trap", "mcp-relay"):
            return "glitch_lock"
        if visual_kind == "facecheck-barrier":
            return "shield_chime"
        return "ocean_ping"
    if beat_idx == 1:
        if visual_kind == "fish-consume":
            return "bio_absorb"
        if visual_kind in ("earth-heart", "pulse-ecg"):
            return "heartbeat_bloom"
        if visual_kind == "maritime-drop":
            return "foghorn_soft"
        return "sonar_deep"
    return "layer_chime"


def main() -> int:
    all_items = ACTS_I_TO_IV + ACTS_V_TO_VII
    assert len(all_items) == 85, f"Expected 85 shorts, got {len(all_items)}"

    SHORTS_SCRIPT_DIR.mkdir(parents=True, exist_ok=True)
    SHORTS_PUBLIC_DIR.mkdir(parents=True, exist_ok=True)
    SHORTS_OUT_DIR.mkdir(parents=True, exist_ok=True)

    catalog: list[dict] = []
    csv_rows: list[list[str]] = []

    for idx, item in enumerate(all_items):
        sid = item["id"]
        num = item["n"]
        next_hint = (
            f"Sigue: S{num + 1:02d} · {all_items[idx + 1]['title']}"
            if idx + 1 < len(all_items)
            else "Fin de temporada · digitalterrakey.com"
        )

        beats = []
        for b_idx, (text, flabel, fval) in enumerate(item["beats"], start=1):
            beats.append(
                {
                    "id": f"{sid}_b{b_idx}",
                    "text": text,
                    "footerLabel": flabel,
                    "footerValue": fval,
                    "sfx": pick_sfx(item["visualKind"], b_idx - 1),
                }
            )

        narration_doc = {
            "brand": "DigitalTerraKey",
            "ticker": "$DTK",
            "domain": "digitalterrakey.com",
            "architectVersion": "ARCHITECT:v1.0.0",
            "format": "short-9x16",
            "shortId": sid,
            "episode": f"SHORT {num:02d}/85 · {item['title']}",
            "voice": "DTK-Narrator-Clone (Qwen3-TTS)",
            "fps": 30,
            "scenes": [
                {
                    "id": f"{sid}_scene",
                    "layerTag": item["act"],
                    "title": item["title"],
                    "accent": item["accent"],
                    "depth": item["depth"],
                    "transitionOut": "none",
                    "beats": beats,
                }
            ],
        }
        (SHORTS_SCRIPT_DIR / f"{sid}.json").write_text(
            json.dumps(narration_doc, ensure_ascii=False, indent=2) + "\n",
            encoding="utf-8",
        )

        visual_meta = {
            "shortId": sid,
            "number": num,
            "totalShorts": len(all_items),
            "actLabel": item["act"],
            "title": item["title"],
            "hookBadge": item["hookBadge"],
            "accent": item["accent"],
            "depth": item["depth"],
            "visualKind": item["visualKind"],
            "keyNodes": item["nodes"],
            "metricLabel": item["metricLabel"],
            "metricValue": item["metricValue"],
            "nextHint": next_hint,
        }
        catalog.append(visual_meta)

        yt_title = f"[{num:02d}/85] {item['title']} | DigitalTerraKey #Shorts"
        if len(yt_title) > 100:
            yt_title = f"[{num:02d}/85] {item['title']} #Shorts"
        yt_desc = (
            f"Capítulo {num:02d} de 85 — {item['act']}\n"
            f"{item['title']}\n\n"
            f"{item['beats'][0][0]} {item['beats'][1][0]}\n\n"
            f"Web oficial y documentación: https://digitalterrakey.com\n"
            f"Contacto: hello@digitalterrakey.com\n"
            f"{next_hint}\n\n"
            f"#DigitalTerraKey #FaceCheck #DTK #Criptografia #Rust #ZeroPII #Shorts"
        )
        csv_rows.append(
            [
                f"DTK-S{num:02d}-{sid}.mp4",
                f"{num:02d}",
                item["act"],
                yt_title,
                yt_desc,
                next_hint,
            ]
        )

    (SHORTS_PUBLIC_DIR / "catalog.json").write_text(
        json.dumps(catalog, ensure_ascii=False, indent=2) + "\n",
        encoding="utf-8",
    )

    csv_path = SHORTS_OUT_DIR / "youtube_upload_manifest.csv"
    with csv_path.open("w", newline="", encoding="utf-8") as fh:
        w = csv.writer(fh)
        w.writerow(["filename", "episode_num", "act", "youtube_title", "youtube_description", "next_hint"])
        w.writerows(csv_rows)

    print(f"Generated {len(all_items)} Short JSON scripts in {SHORTS_SCRIPT_DIR}")
    print(f"Generated visual catalog: {SHORTS_PUBLIC_DIR / 'catalog.json'}")
    print(f"Generated YouTube CSV manifest: {csv_path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
