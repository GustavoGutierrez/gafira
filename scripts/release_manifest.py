#!/usr/bin/env python3
"""Make the signed update manifest of a Gafira release (spec 131).

Gafira asks https://gafira.com/latest.json at start whether there is a newer
version. That file says which version is the latest, where each installer is,
its size and its SHA-256, and carries an Ed25519 signature made with the
release key. The app holds the public key and installs nothing whose manifest
is not signed by it, nor any file whose size or SHA-256 differ.

Make the release key once, and keep a backup of it outside the repository:

    python3 scripts/release_manifest.py keygen KEYS_DIR/gafira-release-2026.ed25519

It prints the public key, which goes in RELEASE_KEYS of
crates/gafira-platform/src/update.rs. The private key never goes in a tracked
folder.

After a release is published (its assets listed in
website/src/data/release-fallback.json, its SHA256SUMS downloaded):

    gh release download vX.Y.Z -p SHA256SUMS -D /tmp/sums
    python3 scripts/release_manifest.py build \\
        --release website/src/data/release-fallback.json \\
        --sums /tmp/sums/SHA256SUMS \\
        --key KEYS_DIR/gafira-release-2026.ed25519 \\
        --out website/public/latest.json

then deploy the website. `check` verifies a manifest against a public key.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import sys
from pathlib import Path

FORMAT = "gafira-update"
VERSION = 1
PAGE = "https://gafira.com/#download"

# The installers an installed copy can update itself from, by the name the
# release gives them. The keys are the ones Gafira looks for.
FILES = [
    ("appimage-x86_64", re.compile(r"^Gafira-(\d+\.\d+\.\d+)-x86_64\.AppImage$")),
    ("deb-amd64", re.compile(r"^gafira_(\d+\.\d+\.\d+)_amd64\.deb$")),
    ("windows-setup-x64", re.compile(r"^Gafira-(\d+\.\d+\.\d+)-Setup-x64\.exe$")),
    ("windows-zip-x64", re.compile(r"^Gafira-(\d+\.\d+\.\d+)-windows-x64\.zip$")),
    ("macos-dmg-arm64", re.compile(r"^Gafira-(\d+\.\d+\.\d+)-macos-arm64\.dmg$")),
]


def _ed25519():
    try:
        from cryptography.hazmat.primitives.asymmetric import ed25519
    except ImportError:
        sys.exit("release_manifest: needs the `cryptography` package (pip install cryptography)")
    return ed25519


def key_id_of(path: str) -> str:
    name = Path(path).name
    return name[: -len(".ed25519")] if name.endswith(".ed25519") else Path(path).stem


def load_key(path: str):
    seed = bytes.fromhex(Path(path).read_text().strip())
    if len(seed) != 32:
        sys.exit(f"release_manifest: {path} is not a 32-byte Ed25519 seed in hex")
    return _ed25519().Ed25519PrivateKey.from_private_bytes(seed)


def public_hex(key) -> str:
    from cryptography.hazmat.primitives import serialization as ser

    return key.public_key().public_bytes(ser.Encoding.Raw, ser.PublicFormat.Raw).hex()


def keygen(path: str) -> None:
    from cryptography.hazmat.primitives import serialization as ser

    target = Path(path)
    if target.exists():
        sys.exit(f"release_manifest: {target} exists; a key is never overwritten")
    target.parent.mkdir(parents=True, exist_ok=True)
    key = _ed25519().Ed25519PrivateKey.generate()
    seed = key.private_bytes(ser.Encoding.Raw, ser.PrivateFormat.Raw, ser.NoEncryption()).hex()
    fd = os.open(target, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
    with os.fdopen(fd, "w") as out:
        out.write(seed + "\n")
    pub = public_hex(key)
    Path(f"{target}.pub").write_text(pub + "\n")
    print(f"Wrote {target} (private, keep a backup) and {target}.pub")
    print(f'("{key_id_of(path)}", "{pub}")')


def read_sums(path: str) -> dict[str, str]:
    sums = {}
    for line in Path(path).read_text().splitlines():
        parts = line.split()
        if len(parts) == 2 and re.fullmatch(r"[0-9a-f]{64}", parts[0]):
            sums[parts[1].lstrip("*")] = parts[0]
    return sums


def manifest_of(release: dict, sums: dict[str, str]) -> dict:
    tag = release["tag"]
    version = tag.lstrip("v")
    if not re.fullmatch(r"\d+\.\d+\.\d+", version):
        sys.exit(f"release_manifest: {tag} is not a version tag vX.Y.Z")
    files = {}
    for asset in release["assets"]:
        for key, pattern in FILES:
            found = pattern.match(asset["name"])
            if not found:
                continue
            if found.group(1) != version:
                sys.exit(f"release_manifest: {asset['name']} is not of {version}")
            digest = sums.get(asset["name"])
            if digest is None:
                sys.exit(f"release_manifest: {asset['name']} has no line in SHA256SUMS")
            if not asset["url"].startswith("https://"):
                sys.exit(f"release_manifest: {asset['url']} is not HTTPS")
            files[key] = {
                "name": asset["name"],
                "url": asset["url"],
                "size": int(asset["size"]),
                "sha256": digest,
            }
    if not files:
        sys.exit("release_manifest: the release has no installer Gafira knows")
    return {
        "version": version,
        "published": release.get("published", ""),
        "notes": release["url"],
        "page": PAGE,
        "files": files,
    }


def build(release_path: str, sums_path: str, key_path: str, out: str) -> None:
    release = json.loads(Path(release_path).read_text())
    manifest = manifest_of(release, read_sums(sums_path))
    text = json.dumps(manifest, sort_keys=True, separators=(",", ":"))
    key = load_key(key_path)
    signed = {
        "format": FORMAT,
        "version": VERSION,
        "algorithm": "ed25519",
        "keyId": key_id_of(key_path),
        "manifest": text,
        "signature": key.sign(text.encode("utf-8")).hex(),
    }
    Path(out).parent.mkdir(parents=True, exist_ok=True)
    Path(out).write_text(json.dumps(signed, indent=2) + "\n")
    print(f"Wrote {out}: Gafira {manifest['version']}, {len(manifest['files'])} files, key {signed['keyId']}")


def check(path: str, public: str) -> None:
    signed = json.loads(Path(path).read_text())
    if (signed.get("format"), signed.get("version"), signed.get("algorithm")) != (FORMAT, VERSION, "ed25519"):
        sys.exit("release_manifest: not a Gafira update manifest")
    key = _ed25519().Ed25519PublicKey.from_public_bytes(bytes.fromhex(public))
    try:
        key.verify(bytes.fromhex(signed["signature"]), signed["manifest"].encode("utf-8"))
    except Exception:  # noqa: BLE001 - any failure is a bad signature
        sys.exit("release_manifest: the signature does not match")
    manifest = json.loads(signed["manifest"])
    print(f"OK: Gafira {manifest['version']}, files {', '.join(sorted(manifest['files']))}")


def main() -> None:
    parser = argparse.ArgumentParser(description="Make or check Gafira's signed update manifest.")
    sub = parser.add_subparsers(dest="command", required=True)
    gen = sub.add_parser("keygen", help="make the release key")
    gen.add_argument("path")
    make = sub.add_parser("build", help="write latest.json for a published release")
    make.add_argument("--release", required=True, help="release-fallback.json of the website")
    make.add_argument("--sums", required=True, help="the release's SHA256SUMS")
    make.add_argument("--key", required=True, help="the private release key")
    make.add_argument("--out", required=True)
    verify = sub.add_parser("check", help="verify latest.json against a public key")
    verify.add_argument("path")
    verify.add_argument("--public", required=True, help="the public key, 64 hex digits")
    args = parser.parse_args()
    if args.command == "keygen":
        keygen(args.path)
    elif args.command == "build":
        build(args.release, args.sums, args.key, args.out)
    else:
        check(args.path, args.public)


if __name__ == "__main__":
    main()
