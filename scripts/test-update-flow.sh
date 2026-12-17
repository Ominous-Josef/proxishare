#!/usr/bin/env bash
# End-to-end test of in-app updates, on Linux, against a local update server.
#
#   scripts/test-update-flow.sh build                        # build test versions A and B
#   scripts/test-update-flow.sh serve tampered|mismatch|good # serve one scenario
#
# `build` needs the updater signing key, as CI has it in its secrets:
#   TAURI_SIGNING_PRIVATE_KEY           the private key (file contents or a path);
#                                       defaults to ~/.tauri/proxishare-updater.key
#   TAURI_SIGNING_PRIVATE_KEY_PASSWORD  its password; asked for (hidden) if unset
# Before building, it checks the password works and that the key matches the
# public key the app is built with. The key and password are never printed.
#
# The test builds use their own app identifier, so they keep their data apart
# from a real ProxiShare install, and an http://127.0.0.1 update endpoint that
# exists only in the --config override below (never in tauri.conf.json).
#
# UPDATE_TEST_PUBKEY (optional) replaces the built-in public key, so the script
# itself can be tried with a throwaway key pair instead of the real one.

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
WORK="$ROOT/src-tauri/target/update-test"
PORT=8787
VERSION_A="1.3.0-test.1"
VERSION_B="1.3.0-test.2"
# Announced by the "mismatch" scenario while serving B's file, signed for B.
VERSION_MISMATCH="1.3.0-test.3"
SERVED_FILE="ProxiShare-update-test.AppImage"

die() { echo "error: $*" >&2; exit 1; }

test_config() {
  local version="$1"
  local pubkey=""
  if [[ -n "${UPDATE_TEST_PUBKEY:-}" ]]; then
    pubkey=",\"pubkey\":\"$UPDATE_TEST_PUBKEY\""
  fi
  cat <<EOF
{
  "version": "$version",
  "identifier": "com.proxishare.updatetest",
  "plugins": {
    "updater": {
      "endpoints": ["http://127.0.0.1:$PORT/latest.json"],
      "dangerousInsecureTransportProtocol": true$pubkey
    }
  }
}
EOF
}

build_one() {
  local name="$1" version="$2"
  local config="$WORK/config-$name.json"
  test_config "$version" > "$config"

  echo "==> Building $name ($version)"
  (cd "$ROOT" && npx tauri build --bundles appimage --config "$config")

  local bundle_dir="$ROOT/src-tauri/target/release/bundle/appimage"
  local image
  image="$(ls "$bundle_dir"/*"_${version}_"*.AppImage 2>/dev/null | head -1)"
  [[ -f "$image" && -f "$image.sig" ]] || die "no signed AppImage for $version in $bundle_dir"

  mkdir -p "$WORK/$name"
  cp "$image" "$WORK/$name/ProxiShare.AppImage"
  cp "$image.sig" "$WORK/$name/ProxiShare.AppImage.sig"
  chmod +x "$WORK/$name/ProxiShare.AppImage"

  # requireSignedVersion relies on the signature recording the version.
  base64 -d "$WORK/$name/ProxiShare.AppImage.sig" | grep -q "version:$version" \
    || die "signature for $name does not record version $version (Tauri CLI too old?)"
}

# Prints the key ID of a minisign public key or signature (both base64-encoded
# files; their second line holds a 2-byte algorithm, then the key ID), in the
# form minisign shows in the key file's comment.
key_id() {
  python3 -I -c '
import base64, sys
data = base64.b64decode(sys.stdin.read()).decode().splitlines()[1]
print(base64.b64decode(data)[2:10][::-1].hex().upper())'
}

# Finds the key and password, then signs a scratch file to prove the password
# works and the key is the one the app trusts, before minutes of building.
prepare_key() {
  local key="${TAURI_SIGNING_PRIVATE_KEY:-$HOME/.tauri/proxishare-updater.key}"
  # The Tauri signer only accepts the key's contents in this variable (as CI's
  # secret holds it), so a path is replaced by the file's contents.
  if [[ -f "$key" ]]; then
    key="$(cat "$key")"
  elif [[ -z "${TAURI_SIGNING_PRIVATE_KEY:-}" ]]; then
    die "TAURI_SIGNING_PRIVATE_KEY is not set and $HOME/.tauri/proxishare-updater.key doesn't exist"
  fi
  export TAURI_SIGNING_PRIVATE_KEY="$key"
  if [[ -z "${TAURI_SIGNING_PRIVATE_KEY_PASSWORD+x}" ]]; then
    read -rs -p "Updater key password: " TAURI_SIGNING_PRIVATE_KEY_PASSWORD
    echo
    export TAURI_SIGNING_PRIVATE_KEY_PASSWORD
  fi

  local probe="$WORK/key-check.bin"
  echo "key check" > "$probe"
  # The signer reads the key and password from the environment.
  (cd "$ROOT" && npx tauri signer sign "$probe" >/dev/null 2>&1) \
    || die "signing failed: wrong password, or the key isn't a valid updater key"

  local pubkey="${UPDATE_TEST_PUBKEY:-}"
  if [[ -z "$pubkey" ]]; then
    pubkey="$(python3 -I -c 'import json, sys; print(json.load(open(sys.argv[1]))["plugins"]["updater"]["pubkey"])' \
      "$ROOT/src-tauri/tauri.conf.json")"
  fi
  local signed_with expected
  signed_with="$(key_id < "$probe.sig")"
  expected="$(printf '%s' "$pubkey" | key_id)"
  [[ "$signed_with" == "$expected" ]] \
    || die "this private key (ID $signed_with) doesn't match the app's public key (ID $expected)"
  echo "==> Signing key OK (ID $expected)"
}

cmd_build() {
  rm -rf "$WORK" && mkdir -p "$WORK"
  prepare_key
  build_one a "$VERSION_A"
  build_one b "$VERSION_B"
  cat <<EOF

Built:
  A (the version you run):  $WORK/a/ProxiShare.AppImage   ($VERSION_A)
  B (the update):           $WORK/b/ProxiShare.AppImage   ($VERSION_B)

Next, quit any running ProxiShare (the test app needs port 51731), then run
the scenarios in this order. "good" goes last because it replaces A with B:
  scripts/test-update-flow.sh serve tampered
  scripts/test-update-flow.sh serve mismatch
  scripts/test-update-flow.sh serve good
EOF
}

cmd_serve() {
  local scenario="${1:-}"
  [[ -f "$WORK/b/ProxiShare.AppImage" ]] || die "run '$0 build' first"
  local dir="$WORK/serve-$scenario"
  rm -rf "$dir" && mkdir -p "$dir"
  cp "$WORK/b/ProxiShare.AppImage" "$dir/$SERVED_FILE"

  local announced="$VERSION_B" expect
  case "$scenario" in
    good)
      expect="The update installs, ProxiShare restarts, and Settings → Updates shows v$VERSION_B." ;;
    tampered)
      printf '\0' >> "$dir/$SERVED_FILE"
      expect="The banner shows \"This update couldn't be verified and was not installed.\" A is unchanged." ;;
    mismatch)
      announced="$VERSION_MISMATCH"
      expect="The banner offers $VERSION_MISMATCH, then shows \"This update couldn't be verified\" (signed for $VERSION_B). A is unchanged." ;;
    *)
      die "scenario must be tampered, mismatch or good" ;;
  esac

  local signature
  signature="$(cat "$WORK/b/ProxiShare.AppImage.sig")"
  local url="http://127.0.0.1:$PORT/$SERVED_FILE"
  cat > "$dir/latest.json" <<EOF
{
  "version": "$announced",
  "notes": "Update flow test ($scenario)",
  "pub_date": "$(date -u +%Y-%m-%dT%H:%M:%SZ)",
  "platforms": {
    "linux-x86_64-appimage": { "url": "$url", "signature": "$signature" },
    "linux-x86_64": { "url": "$url", "signature": "$signature" }
  }
}
EOF

  cat <<EOF
Scenario: $scenario
In another terminal, start the version you're testing:
  $WORK/a/ProxiShare.AppImage
Within about 30 seconds the update banner appears (or use Settings → Updates →
Check now). Click "Install and restart".

Expected: $expect

Serving on http://127.0.0.1:$PORT. Press Ctrl+C to stop.
EOF
  python3 -m http.server "$PORT" --bind 127.0.0.1 --directory "$dir"
}

case "${1:-}" in
  build) cmd_build ;;
  serve) cmd_serve "${2:-}" ;;
  *) sed -n '2,6p' "$0"; exit 1 ;;
esac
