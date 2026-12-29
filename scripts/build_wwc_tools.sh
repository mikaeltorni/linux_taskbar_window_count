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

sources_newer_than_dist() {
  local bin="$DIST_BIN" newest
  [ -f "$bin" ] || return 0
  newest="$(find "$REPO_ROOT/src" "$REPO_ROOT/Cargo.toml" "$REPO_ROOT/Cargo.lock" \
    -type f -newer "$bin" 2>/dev/null | head -1 || true)"
  [ -n "$newest" ]
}

dist_is_fresh() {
  have_binary "$DIST_BIN" && ! sources_newer_than_dist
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

# Build and install using local Cargo.
# Parameters: none
# Returns: zero on success or a nonzero failure status.
build_with_cargo() {
  printf '%s\n' "build_with_cargo parameters=none" >&2
  wwc_log_stderr INFO "Building with local cargo…"
  (
    cd "$REPO_ROOT"
    cargo build --locked --release --bin wwc-tools
  )
  mkdir -p "$DIST_DIR"
  install -m 0755 "$TARGET_BIN" "$DIST_BIN"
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

# Build and install using the available container engine.
# Parameters: none
# Returns: zero on success or a nonzero failure status.
build_with_container() {
  printf '%s\n' "build_with_container parameters=none" >&2
  local engine
  engine="$(container_engine)" || {
    wwc_log_stderr ERROR "Neither docker nor podman is available for containerized build."
    printf '%s\n' "build_with_container result=1" >&2
    return 1
  }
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
  install -m 0755 "$TARGET_BIN" "$DIST_BIN"
  local status=$?
  printf '%s\n' "build_with_container result=$status" >&2
  return "$status"
}

# Select a build route and report the resulting executable.
# Parameters: none
# Returns: zero on success or a nonzero failure status.
main() {
  printf '%s\n' "main parameters=none" >&2
  if ensure_cargo_on_path; then
    build_with_cargo
  elif dist_is_fresh; then
    wwc_log_stderr INFO "Using existing $DIST_BIN (cargo unavailable; sources not newer)"
  elif build_with_container; then
    :
  elif have_binary "$TARGET_BIN"; then
    if find "$REPO_ROOT/src" "$REPO_ROOT/Cargo.toml" "$REPO_ROOT/Cargo.lock" \
         -type f -newer "$TARGET_BIN" 2>/dev/null | head -1 | grep -q .; then
      wwc_log_stderr ERROR "Cannot promote stale $TARGET_BIN (sources are newer; install cargo or docker/podman)."
      exit 1
    fi
    wwc_log_stderr WARN "Promoting existing $TARGET_BIN without rebuild (no cargo/container)"
    mkdir -p "$DIST_DIR"
    install -m 0755 "$TARGET_BIN" "$DIST_BIN"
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

main "$@"
