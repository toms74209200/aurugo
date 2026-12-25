#!/bin/bash
set -u

root=$(git rev-parse --show-toplevel) || exit 2
cd "$root" || exit 2
mkdir -p out || exit 2
[ -n "${SMALL_LOCKED:-}" ] || exec env SMALL_LOCKED=1 flock out/small.lock "$0" "$@"
rm -f out/small.lcov
host=$(rustc --print host-tuple) || exit 2
host=${host^^}
export "CARGO_TARGET_${host//-/_}_RUNNER=$root/scripts/limit.sh"
scripts/cargo-llvm-cov.sh --version >/dev/null || exit 2
scripts/cargo-llvm-cov.sh --quiet --lib --bins --lcov --output-path out/small.lcov && exit 0
[ -e out/small.lcov ] && exit 2
exit 1
