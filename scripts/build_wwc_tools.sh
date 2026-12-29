#!/usr/bin/env bash
# build_wwc_tools.sh — Build the wwc-tools Rust binary for installers and CI.
#
# Preference order:
#   1. Local cargo/rustc (PATH or ~/.cargo/bin) — always run incremental
#      `cargo build --release --locked` then install into dist/wwc-tools.
#   2. Existing fresh dist/wwc-tools only when cargo is unavailable and sources
#      are not newer than the binary (offline / no-toolchain fallback).
#   3. Docker/Podman rust:1.99.1-bookworm image when cargo is missing.
#
# Usage:
#   bash scripts/build_wwc_tools.sh           # build into dist/wwc-tools
#   bash scripts/build_wwc_tools.sh --print   # print path to binary (build if needed)

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
DIST_DIR="$REPO_ROOT/dist"
DIST_BIN="$DIST_DIR/wwc-tools"
TARGET_BIN="$REPO_ROOT/target/release/wwc-tools"
TWC_LOG_COMPONENT=build_wwc_tools
# shellcheck source=../lib/logging.sh
source "$REPO_ROOT/lib/logging.sh"
PRINT_ONLY=0
RUST_IMAGE="${TWC_RUST_IMAGE:-rust:1.99.1-bookworm}"

usage() {
  cat >&2 <<'EOF'
Usage: bash scripts/build_wwc_tools.sh [--print]

Build the wwc-tools release binary into dist/wwc-tools.
With --print, also write the absolute binary path to stdout.
EOF
}

while [ $# -gt 0 ]; do
  case "$1" in
    --print) PRINT_ONLY=1; shift ;;
    -h|--help) usage; exit 0 ;;
    *) wwc_log_stderr ERROR "Unknown argument: $1"; usage; exit 1 ;;
  esac
done

# reclaim_build_artifacts_for_invoker — When this script runs under sudo, cargo
# writes root-owned dist/ and target/. Hand them back to SUDO_USER so a later
# non-root `bash install.sh` can rebuild without permission errors.
reclaim_build_artifacts_for_invoker() {
  local owner
  [ "$(id -u)" -eq 0 ] || return 0
  owner="${SUDO_USER:-}"
  [ -n "$owner" ] && [ "$owner" != root ] || return 0
  for path in "$DIST_DIR" "$REPO_ROOT/target" "$REPO_ROOT/.cargo-container"; do
    [ -e "$path" ] || continue
    if ! chown -R "$owner:$owner" "$path"; then
      wwc_log_stderr ERROR "Could not chown $path to $owner (sudo-built artifacts would block later non-root rebuilds)"
      return 1
    fi
  done
}

have_binary() { [ -x "$1" ]; }

# Require an executable with no newer sources and a successful source scan.
# Parameters: $1 - candidate binary path.
# Returns: zero only when the binary is current.
binary_is_fresh() {
  printf 'binary_is_fresh bin=%s\n' "$1" >&2
  local newer status=1
  if [[ -f "$1" && -x "$1" ]] &&
     newer="$(find "$REPO_ROOT/src" "$REPO_ROOT/Cargo.toml" "$REPO_ROOT/Cargo.lock" \
       -type f -newer "$1" -print -quit)" && [[ -z "$newer" ]]; then
    status=0
  fi
  printf 'binary_is_fresh result=%s\n' "$status" >&2
  return "$status"
}

# ensure_cargo_on_path — Prefer rustup cargo when present. When HOME is a
# sandbox (installer tests) or /root (sudo), the rustup proxy on PATH still
# needs the real user's CARGO_HOME/RUSTUP_HOME or it reports "no default
# toolchain".
ensure_cargo_on_path() {
  if [ -x "$HOME/.cargo/bin/cargo" ]; then
    # shellcheck disable=SC1091
    [ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
    export PATH="$HOME/.cargo/bin:$PATH"
  fi
  if ! command -v cargo >/dev/null 2>&1; then
    return 1
  fi
  if [ -z "${RUSTUP_HOME:-}" ] && [ ! -d "$HOME/.rustup" ]; then
    local cargo_bin cargo_root rustup_dir
    cargo_bin="$(command -v cargo)"
    cargo_root="$(cd "$(dirname "$cargo_bin")/.." && pwd)"
    rustup_dir="$(cd "$cargo_root/../.rustup" 2>/dev/null && pwd || true)"
    if [ -d "$rustup_dir" ]; then
      export CARGO_HOME="${CARGO_HOME:-$cargo_root}"
      export RUSTUP_HOME="$rustup_dir"
      wwc_log_stderr INFO "Using rustup toolchain at $RUSTUP_HOME (HOME has no .rustup)"
    fi
  fi
  command -v cargo >/dev/null 2>&1
}

# Build using local Cargo.
# Parameters: none
# Returns: zero on success or a nonzero failure status.
build_with_cargo() {
  printf '%s\n' "build_with_cargo parameters=none" >&2
  wwc_log_stderr INFO "Building with local cargo…"
  (
    cd "$REPO_ROOT"
    cargo build --locked --release --bin wwc-tools
  )
  local status=$?
  printf '%s\n' "build_with_cargo result=$status" >&2
  return "$status"
}

container_engine() {
  if command -v docker >/dev/null 2>&1; then
    printf '%s\n' docker
  elif command -v podman >/dev/null 2>&1; then
    printf '%s\n' podman
  else
    return 1
  fi
}

# Publish a fully copied executable by replacing the destination atomically.
# Parameters: none
# Returns: zero after publication or a nonzero staging or rename status.
publish_target() (
  printf '%s\n' "publish_target parameters=none" >&2
  mkdir -p "$DIST_DIR"
  local staged
  staged="$(mktemp "$DIST_DIR/.wwc-tools.XXXXXXXX")"
  trap 'rm -f -- "$staged"' EXIT
  install -m 0755 "$TARGET_BIN" "$staged"
  mv -fT -- "$staged" "$DIST_BIN"
  printf '%s\n' "publish_target result=0" >&2
)

# Build using the selected container engine.
# Parameters: $1 - detected engine command.
# Returns: zero after a successful container build or a nonzero failure status.
build_with_container() {
  printf 'build_with_container engine=%s\n' "$1" >&2
  local engine="$1"
  wwc_log_stderr INFO "Building with $engine ($RUST_IMAGE)…"
  mkdir -p "$DIST_DIR" "$REPO_ROOT/target"
  "$engine" run --rm \
    --user "$(id -u):$(id -g)" \
    -e CARGO_HOME=/src/.cargo-container \
    -e CARGO_TARGET_DIR=/src/target \
    -v "$REPO_ROOT:/src:rw" \
    -w /src \
    "$RUST_IMAGE" \
    cargo build --locked --release --bin wwc-tools
  local status=$?
  printf '%s\n' "build_with_container result=$status" >&2
  return "$status"
}

# Select a build route and report the resulting executable.
# Parameters: none
# Returns: zero on success or a nonzero failure status.
main() {
  printf '%s\n' "main parameters=none" >&2
  local engine
  if ensure_cargo_on_path; then
    build_with_cargo
    publish_target
  elif binary_is_fresh "$DIST_BIN"; then
    wwc_log_stderr INFO "Using existing $DIST_BIN (cargo unavailable; sources not newer)"
  elif engine="$(container_engine)"; then
    build_with_container "$engine"
    publish_target
  elif have_binary "$TARGET_BIN"; then
    if ! binary_is_fresh "$TARGET_BIN"; then
      wwc_log_stderr ERROR "Cannot promote stale $TARGET_BIN (sources are newer; install cargo or docker/podman)."
      exit 1
    fi
    wwc_log_stderr WARN "Promoting existing $TARGET_BIN without rebuild (no cargo/container)"
    publish_target
  else
    wwc_log_stderr ERROR "Cannot build wwc-tools: install cargo (rustup or apt install cargo) or docker/podman."
    exit 1
  fi

  if ! have_binary "$DIST_BIN"; then
    wwc_log_stderr ERROR "Build finished but $DIST_BIN is missing or not executable."
    exit 1
  fi

  reclaim_build_artifacts_for_invoker || exit 1

  if [ "$PRINT_ONLY" -eq 1 ]; then
    printf '%s\n' "$DIST_BIN"
  else
    wwc_log_stderr INFO "Ready: $DIST_BIN"
  fi
  local status=$?
  printf '%s\n' "main result=$status" >&2
  return "$status"
}

main
