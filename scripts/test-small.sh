#!/bin/bash
set -u

root=$(git rev-parse --show-toplevel) || exit 2
cd "$root" || exit 2
mkdir -p out || exit 2
[ -n "${SMALL_LOCKED:-}" ] || exec env SMALL_LOCKED=1 flock out/small.lock "$0" "$@"
report=out/small.lcov
fresh=$report.fresh
export LIMIT_UNFINISHED="$root/out/small.unfinished"
rm -f "$fresh" "$LIMIT_UNFINISHED" || exit 2
# another run may still have to judge the report, so only a failure removes it
trap 'rm -f "$report" "$fresh" "$LIMIT_UNFINISHED"' EXIT
host=$(rustc --print host-tuple) || exit 2
host=${host^^}
export "CARGO_TARGET_${host//-/_}_RUNNER=$root/scripts/limit.sh"
scripts/cargo-llvm-cov.sh --version >/dev/null || exit 2
# only what rustc reuses by content stays from the last run: an old build or profile would count in the report
export CARGO_LLVM_COV_TARGET_DIR="$root/target/llvm-cov-target"
mkdir -p "$CARGO_LLVM_COV_TARGET_DIR" || exit 2
find "$CARGO_LLVM_COV_TARGET_DIR" -type f ! -path '*/incremental/*' -delete || exit 2
if scripts/cargo-llvm-cov.sh --no-clean --quiet --lib --bins --lcov --output-path "$fresh"; then
	mv "$fresh" "$report" || exit 2
	trap - EXIT
	exit 0
fi
[ -e "$fresh" ] || [ -e "$LIMIT_UNFINISHED" ] && exit 2
exit 1
