#!/usr/bin/env python3
"""Checks a release's update files before it is published.

    scripts/verify-release.py <dir> <version> [tauri.conf.json]

<dir> holds the release's latest.json and *.sig files, e.g. from
`gh release download <tag> -D <dir> -p latest.json -p '*.sig'`.

Fails unless latest.json announces <version>, has an entry for every
installer we ship, and every signature (in latest.json and in the .sig
files) was made with the key whose public half the app is built with,
for <version>. Run with `python3 -I`.
"""

import base64
import json
import os
import sys

# Every installer type the release workflow builds. The updater looks for
# "{os}-{arch}-{installer}" first, then "{os}-{arch}".
REQUIRED_ENTRIES = {
    "darwin-aarch64",
    "darwin-aarch64-app",
    "darwin-x86_64",
    "darwin-x86_64-app",
    "linux-x86_64",
    "linux-x86_64-appimage",
    "linux-x86_64-deb",
    "linux-x86_64-rpm",
    "windows-x86_64",
    "windows-x86_64-msi",
    "windows-x86_64-nsis",
}


def decoded_lines(b64_text):
    return base64.b64decode(b64_text.strip()).decode().splitlines()


def key_id(minisign_line):
    """Key ID as minisign prints it in the key file's comment."""
    return base64.b64decode(minisign_line)[2:10][::-1].hex().upper()


def signature_info(sig_b64):
    """(key ID, signed version or None) of a Tauri updater signature."""
    lines = decoded_lines(sig_b64)
    version = next(
        (field[len("version:"):] for field in lines[2].split("\t") if field.startswith("version:")),
        None,
    )
    return key_id(lines[1]), version


def main():
    if len(sys.argv) not in (3, 4):
        sys.exit(__doc__)
    directory, version = sys.argv[1], sys.argv[2]
    config_path = sys.argv[3] if len(sys.argv) == 4 else "src-tauri/tauri.conf.json"

    with open(config_path) as f:
        expected_key = key_id(decoded_lines(json.load(f)["plugins"]["updater"]["pubkey"])[1])

    problems = []

    def check_signature(label, sig_b64):
        try:
            key, signed_version = signature_info(sig_b64)
        except Exception as e:  # malformed signature
            problems.append(f"{label}: unreadable signature ({e})")
            return
        if key != expected_key:
            problems.append(f"{label}: signed with key {key}, expected {expected_key}")
        if signed_version != version:
            problems.append(f"{label}: signed for version {signed_version}, expected {version}")

    with open(os.path.join(directory, "latest.json")) as f:
        manifest = json.load(f)
    if manifest.get("version") != version:
        problems.append(f"latest.json: version {manifest.get('version')}, expected {version}")

    platforms = manifest.get("platforms", {})
    for missing in sorted(REQUIRED_ENTRIES - platforms.keys()):
        problems.append(f"latest.json: no entry for {missing}")
    for name, entry in sorted(platforms.items()):
        check_signature(f"latest.json {name}", entry.get("signature", ""))

    sig_files = sorted(f for f in os.listdir(directory) if f.endswith(".sig"))
    if not sig_files:
        problems.append("no .sig files downloaded")
    for name in sig_files:
        with open(os.path.join(directory, name)) as f:
            check_signature(name, f.read())

    if problems:
        for problem in problems:
            # GitHub Actions shows these as error annotations.
            print(f"::error::{problem}")
        sys.exit(1)
    print(
        f"OK: latest.json {version}, {len(platforms)} entries, "
        f"{len(sig_files)} signature files, all signed with key {expected_key} for {version}"
    )


if __name__ == "__main__":
    main()
