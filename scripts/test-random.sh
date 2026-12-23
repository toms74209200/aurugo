#!/bin/bash
set -u

[ $# -le 1 ] || { echo "usage: test-random.sh [<seed>]" >&2; exit 2; }
seed=${1:-5}
root=$(git rev-parse --show-toplevel) || exit 2
cd "$root" || exit 2
for tool in cargo rustc go gofmt; do
	command -v "$tool" >/dev/null || { echo "test-random: $tool not found" >&2; exit 2; }
done
cargo build --quiet || exit 2
work=$(mktemp -d) || exit 2
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/go/sample" || exit 2
cargo run --quiet --example random_programs -- "$work" "$seed" || exit 2

if ! target/debug/aurugo "$work/sample.rs" "$work/go/sample"; then
	echo "FAIL aurugo rejects a random program"
	exit 1
fi
if ! unformatted=$(gofmt -d "$work/go/sample" 2>&1) || [ -n "$unformatted" ]; then
	echo "FAIL gofmt rejects or changes the output"
	echo "$unformatted"
	exit 1
fi

cp tests/random/run.rs "$work/" || exit 2
sed -i 's/^    traced$/    crate::traced(call, traced)/' "$work/sample.rs" || exit 2
cat "$work/shown.rs" >>"$work/sample.rs" || exit 2
rustc --edition 2024 --cap-lints allow -C overflow-checks=on -o "$work/rust" "$work/run.rs" || exit 2
"$work/rust" >"$work/expected.txt" || exit 2
grep -q '^  call ' "$work/expected.txt" || { echo "test-random: the Rust program shows no calls" >&2; exit 2; }

cp tests/random/run.go "$work/calls.go" "$work/go/" || exit 2
cp tests/random/trace.go "$work/shown.go" "$work/go/sample/" || exit 2
printf 'module fixture\n\ngo 1.27\n' >"$work/go/go.mod" || exit 2
sed -i 's/^\treturn traced$/\treturn Traced(call, traced)/' "$work/go/sample/sample.go" || exit 2
if ! (cd "$work/go" && go run . >"$work/actual.txt"); then
	echo "FAIL the Go program does not build or run"
	exit 1
fi
if ! diff -U 5 "$work/expected.txt" "$work/actual.txt"; then
	echo "FAIL Go gives other results or another order of calls than rustc"
	exit 1
fi
