#!/usr/bin/env python3
"""Official YouTube Data API v3 uploader for DigitalTerraKey Shorts & documentary episodes.

Uses official OAuth 2.0 credentials (client_secrets.json) obtained by the channel owner
and reads metadata from video/out/shorts/youtube_upload_manifest.csv.
"""

from __future__ import annotations

import argparse
import csv
import json
from pathlib import Path

SCOPES = ["https://www.googleapis.com/auth/youtube.upload"]


def main() -> int:
    parser = argparse.ArgumentParser(description="Upload DigitalTerraKey Shorts via official YouTube Data API v3.")
    parser.add_argument(
        "--client-secrets",
        required=True,
        help="Path to Google Cloud OAuth 2.0 Desktop client_secrets.json",
    )
    parser.add_argument(
        "--manifest",
        default=str(Path(__file__).resolve().parent.parent / "out" / "shorts" / "youtube_upload_manifest.csv"),
    )
    parser.add_argument("--start", type=int, default=1)
    parser.add_argument("--end", type=int, default=85)
    parser.add_argument("--privacy", default="public", choices=["public", "unlisted", "private"])
    parser.add_argument(
        "--token-cache",
        default=str(Path(__file__).resolve().parent / ".youtube_token.json"),
    )
    args = parser.parse_args()

    from google.auth.transport.requests import Request
    from google.oauth2.credentials import Credentials
    from google_auth_oauthlib.flow import InstalledAppFlow
    from googleapiclient.discovery import build
    from googleapiclient.http import MediaFileUpload

    token_path = Path(args.token_cache)
    creds = None
    if token_path.is_file():
        creds = Credentials.from_authorized_user_file(str(token_path), SCOPES)
    if not creds or not creds.valid:
        if creds and creds.expired and creds.refresh_token:
            creds.refresh(Request())
        else:
            flow = InstalledAppFlow.from_client_secrets_file(args.client_secrets, SCOPES)
            creds = flow.run_local_server(port=0)
        token_path.write_text(creds.to_json(), encoding="utf-8")

    youtube = build("youtube", "v3", credentials=creds)
    manifest_path = Path(args.manifest)
    shorts_dir = manifest_path.parent
    done_log = shorts_dir / ".uploaded_ids.json"
    uploaded = json.loads(done_log.read_text(encoding="utf-8")) if done_log.is_file() else {}

    with manifest_path.open("r", encoding="utf-8") as fh:
        rows = list(csv.DictReader(fh))

    for row in rows:
        num = int(row["episode_num"])
        if not (args.start <= num <= args.end):
            continue
        fname = row["filename"]
        if fname in uploaded:
            print(f"[SKIP] {fname} already uploaded -> https://youtube.com/shorts/{uploaded[fname]}")
            continue
        fpath = shorts_dir / fname
        if not fpath.is_file():
            print(f"[WARN] Missing rendered file: {fpath}")
            continue

        body = {
            "snippet": {
                "title": row["youtube_title"],
                "description": row["youtube_description"],
                "tags": [
                    "DigitalTerraKey",
                    "FaceCheck",
                    "DTK",
                    "Criptografia",
                    "Rust",
                    "ZeroPII",
                    "Shorts",
                ],
                "categoryId": "28",  # Science & Technology
                "defaultLanguage": "es",
            },
            "status": {
                "privacyStatus": args.privacy,
                "selfDeclaredMadeForKids": False,
            },
        }
        media = MediaFileUpload(str(fpath), chunksize=4 * 1024 * 1024, resumable=True, mimetype="video/mp4")
        req = youtube.videos().insert(part="snippet,status", body=body, media_body=media)
        resp = None
        while resp is None:
            _, resp = req.next_chunk()
        vid_id = resp["id"]
        uploaded[fname] = vid_id
        done_log.write_text(json.dumps(uploaded, indent=2), encoding="utf-8")
        print(f"[OK] {fname} -> https://youtube.com/shorts/{vid_id}", flush=True)

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
