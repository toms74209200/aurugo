#!/bin/bash
set -u

# lists the chains of iterators, runs the adapters of the library beside a model of the Go,
# and fails for each chain that aurugo accepts although the two differ.
#
# The model is the mirrors in tests/chains/helpers.rs, one for each helper that src/go.rs writes.
# It fails too when the two drift apart: when the text of a helper changes, or when the Go of a
# chain has other helpers or another order of them. What it does not see is a mirror that was
# wrong from the start, or a helper that gets another number or closure than the chain has: the
# fixtures and the random programs run the Go itself.
#
# Without arguments it runs what CI does. A deeper run takes no limits of time and memory:
# test-chains.sh all 3 32 lists all adapters up to 3 in a row, with 32 inputs for each chain
[ $# -eq 0 ] || [ $# -eq 3 ] || { echo "usage: test-chains.sh [(few | all) <depth> <inputs>]" >&2; exit 2; }
root=$(git rev-parse --show-toplevel) || exit 2
cd "$root" || exit 2
source scripts/programs.sh || exit 2
command -v cargo >/dev/null || { echo "test-chains: cargo not found" >&2; exit 2; }
cargo build --quiet --release --example chains || exit 2
work=$(mktemp -d) || exit 2
trap 'rm -rf "$work"' EXIT
trap 'exit 2' INT TERM
take target/release/examples/chains
if [ $# -eq 3 ]; then
	"$work/chains" "$@"
	exit
fi
result=0
for listing in "all 2 32" "few 3 32"; do
	read -ra listing <<<"$listing"
	limited "$work/chains" "${listing[@]}"
	status=$?
	[ "$status" -eq 0 ] && continue
	[ "$status" -eq 1 ] || exit 2
	result=1
done
exit $result
