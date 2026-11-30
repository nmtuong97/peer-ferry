#!/usr/bin/env bash
# Source build, initial configuration and bounded delivery check for macOS.
set -euo pipefail
[[ "$(uname -s)" == Darwin ]] || { echo "Run this script on macOS." >&2; exit 1; }
root="$(cd "$(dirname "$0")/.." && pwd)"
cargo_root="${CARGO_HOME:-$HOME/.cargo}"
bin="${PEERFERRY_BIN:-$cargo_root/bin/peerferry}"
local_bin="${PEERFERRY_LOCALSEND:-localsend-cli}"
codex_bin="${PEERFERRY_CODEX:-codex}"
need() { command -v "$1" >/dev/null 2>&1 || { printf "Missing executable: %s\n" "$1" >&2; exit 1; }; }
case "${1:-build}" in
  build)
    need cargo; need rustc
    cd "$root"
    rustc --version
    cargo test --all-targets
    cargo install --path . --root "$cargo_root"
    "$cargo_root/bin/peerferry" --version
    printf "Installed at %s/bin/peerferry\n" "$cargo_root"
    ;;
  init)
    need "$bin"; need "$local_bin"; need "$codex_bin"
    "$local_bin" --version; "$codex_bin" --version
    echo "Use the same private 64-character secret on both devices. Generate it once with peerferry secret."
    "$bin" init --node mac --peer windows --localsend "$(command -v "$local_bin")" --codex "$(command -v "$codex_bin")"
    "$bin" doctor
    ;;
  register)
    need "$bin"
    "$bin" doctor
    "$bin" register
    ;;
  ping)
    need "$bin"
    seconds="${2:-180}"
    [[ "$seconds" =~ ^[1-9][0-9]{0,2}$ ]] && (( seconds <= 600 )) || { echo "Timeout must be 1–600 seconds." >&2; exit 2; }
    "$bin" doctor >/dev/null
    # One submission only. The daemon owns retries; this script never resubmits.
    queued="$("$bin" send "PeerFerry smoke test: macOS $(date -u +%Y-%m-%dT%H:%M:%SZ)")"
    id="$(printf "%s\n" "$queued" | awk -F '"' '$2=="id" {print $4; exit}')"
    [[ "$id" =~ ^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$ ]] || { echo "Cannot parse queued message ID." >&2; exit 1; }
    printf "Message ID: %s\n" "$id"
    deadline=$((SECONDS + seconds))
    while (( SECONDS < deadline )); do
      record="$("$bin" get "$id")"
      state="$(printf "%s\n" "$record" | awk -F '"' '$2=="state" {print $4; exit}')"
      printf "State: %s\n" "$state"
      case "$state" in
        delivered) echo "PASS: authenticated peer ACK received."; exit 0 ;;
        delivery_unknown) echo "FAIL: retry limit or expiry." >&2; exit 1 ;;
        queued|awaiting_ack) sleep 2 ;;
        *) echo "Unexpected message state." >&2; exit 1 ;;
      esac
    done
    printf "NOT VERIFIED: no ACK within timeout. Do not resubmit automatically. Check peerferry get %s.\n" "$id" >&2
    exit 2
    ;;
  *) echo "Usage: bash scripts/macos.sh {build|init|register|ping [seconds]}" >&2; exit 2 ;;
esac
