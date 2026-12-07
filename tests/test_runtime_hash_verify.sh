#!/usr/bin/env bash
# Verify lib/component_runtime.sh hash-verifies the support file it sources
# dynamically (lib/wwc_bin.sh) against its pinned sha256 and aborts on mismatch.
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
runtime="$repo_root/lib/component_runtime.sh"
pin="$(sed -n 's/^_WWC_BIN_SHA256="\([0-9a-f]\{64\}\)"$/\1/p' "$runtime")"
[[ -n "$pin" ]] || { printf 'FAIL: no _WWC_BIN_SHA256 pin in lib/component_runtime.sh\n' >&2; exit 1; }
actual="$(sha256sum "$repo_root/lib/wwc_bin.sh" | awk '{print $1}')"
[[ "$actual" == "$pin" ]] || { printf 'FAIL: pin %s != actual %s\n' "$pin" "$actual" >&2; exit 1; }

scratch="$(mktemp -d)"
trap 'rm -rf -- "$scratch"' EXIT
mkdir -p "$scratch/lib"
cp "$repo_root/lib/component_runtime.sh" "$repo_root/lib/wwc_bin.sh" "$scratch/lib/"

# Run the runtime's dynamic source path and report whether wwc_bin.sh got sourced.
probe() {
  SCRIPT_DIR="$scratch" bash -c '
    source "$1/lib/component_runtime.sh" >/dev/null 2>&1
    ISC_COMPONENTS=("badge_position|Badge position|on|true")
    _wwc_selection_config selected "" >/dev/null 2>&1 || true
    if declare -F ensure_wwc_bin >/dev/null 2>&1; then printf sourced; else printf refused; fi
  ' _ "$scratch"
}

good="$(probe)"
[[ "$good" == sourced ]] || { printf 'FAIL: intact wwc_bin.sh was refused (%s)\n' "$good" >&2; exit 1; }
printf '# tampered\n' >>"$scratch/lib/wwc_bin.sh"
bad="$(probe)"
[[ "$bad" == refused ]] || { printf 'FAIL: tampered wwc_bin.sh was sourced (%s)\n' "$bad" >&2; exit 1; }

printf 'PASS: dynamic support source is sha256-verified against the pin and aborts on mismatch (%s)\n' "$pin"
