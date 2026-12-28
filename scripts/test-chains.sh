#!/bin/bash
set -u

# lists chains of iterators, runs the adapters of the library beside a model of the Go,
# and fails for each chain that aurugo accepts although the two differ.
#
# The model is the mirrors in tests/chains/helpers.rs, one for each helper of src/go.rs that the
# listed adapters and uses need. Some have none: foldIter runs the mirror of valuesOf, flattenIter
# does the work of mapIter, also from the end, nextBack is a call of the mirror, and iterInclusiveBy
# runs the mirrors of iterInclusive and stepByIter. Helpers of adapters and uses that are not
# listed, such as allIter, productIter and untilErr, are not compared. collectIter, collectText
# and sumIter are compared only inside untilNone, where they ask as they do alone.
#
# It fails too when the model and the helpers drift apart: when the text of a helper changes, or
# when the Go of a chain has other helpers or another order of them. What it does not see is a
# mirror that was wrong from the start, or a helper that gets another number or closure than the
# chain has: the fixtures and the random programs run the Go itself. For chains of 3 steps or more
# it reads only the Go that asks for `next`, and takes the same model for every other use as long
# as that does what the library does. For chains of 2 steps it reads the Go of every use, and takes
# its model when a lent iterator is asked again after that use: later asks do not change the Go
# before them. Only shorter chains show if they do. It prints how many uses these are.
# When aurugo refuses the start of a program, it does not translate those that go on from there: they
# are refused too, as aurugo reads a program from its start.
#
# Without arguments it runs what CI does. A deeper run takes no limits of time and memory:
# test-chains.sh all 0 3 32 lists all adapters, from none to 3 in a row, with 32 inputs for each
# chain. Only `all` has chains that start at a range too. The second listing of CI starts at 3, as
# the first one has every shorter chain of it.
[ $# -eq 0 ] || [ $# -eq 4 ] || { echo "usage: test-chains.sh [(few | all) <shortest> <longest from 2 to 8> <inputs from 1>]" >&2; exit 2; }
root=$(git rev-parse --show-toplevel) || exit 2
cd "$root" || exit 2
source scripts/programs.sh || exit 2
command -v cargo >/dev/null || { echo "test-chains: cargo not found" >&2; exit 2; }
cargo build --quiet --release --example chains || exit 2
work=$(mktemp -d) || exit 2
trap 'rm -rf "$work"' EXIT
trap 'exit 2' INT TERM
take target/release/examples/chains
if [ $# -eq 4 ]; then
	"$work/chains" "$@"
	exit
fi
result=0
for listing in "all 0 2 32" "few 3 3 32"; do
	read -ra listing <<<"$listing"
	limited "$work/chains" "${listing[@]}"
	status=$?
	[ "$status" -eq 0 ] && continue
	[ "$status" -eq 1 ] || exit 2
	result=1
done
exit $result
