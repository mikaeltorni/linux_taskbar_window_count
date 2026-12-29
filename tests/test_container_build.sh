#!/usr/bin/env bash
# Exercise the real builder without a host toolchain or container daemon.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
sandbox=$(mktemp -d)
trap 'rm -rf "$sandbox"' EXIT
cd "$sandbox"
mkdir -p bin scripts lib src dist target/release
cp "$root/scripts/build_wwc_tools.sh" scripts/
cp "$root/lib/logging.sh" lib/
touch Cargo.toml Cargo.lock src/main.rs
for tool in dirname mkdir date id find head grep install mktemp mv rm; do
  ln -s "$(command -v "$tool")" "bin/$tool"
done
export HOME=$sandbox
unset SUDO_USER
for scenario in failed stale_failed install_failed success offline_stale offline_fresh; do
  echo "$scenario"
  printf old > dist/wwc-tools
  printf cached > target/release/wwc-tools
  chmod +x dist/wwc-tools target/release/wwc-tools
  touch -t 200001010000 dist/wwc-tools
  case "$scenario" in
    stale_failed|offline_stale) touch -t 200001010000 target/release/wwc-tools ;;
  esac
  rm -f bin/docker
  if [[ $scenario != offline_* ]]; then
    cat > bin/docker <<'MOCK'
#!/bin/bash
[[ $scenario != *failed || $scenario == install_failed ]] || exit 42
printf built > target/release/wwc-tools
MOCK
    chmod +x bin/docker
  fi
  if [[ $scenario == install_failed ]]; then
    rm bin/install
    printf '%s\n' '#!/bin/bash' 'echo partial > "${!#}"' 'exit 9' > bin/install
    chmod +x bin/install
  else
    ln -sf "$(command -v install)" bin/install
  fi
  status=0
  scenario=$scenario PATH="$sandbox/bin" /bin/bash scripts/build_wwc_tools.sh --print > result || status=$?
  case "$scenario" in
    success|offline_fresh)
      expected=built
      [[ $scenario != offline_fresh ]] || expected=cached
      [[ $status == 0 && $(<result) == "$sandbox/dist/wwc-tools" ]]
      [[ $(<dist/wwc-tools) == "$expected" && -x dist/wwc-tools ]] ;;
    *)
      [[ $status != 0 && ! -s result && $(<dist/wwc-tools) == old ]] ;;
  esac
  [[ $(ls -A dist) == wwc-tools ]]
done
