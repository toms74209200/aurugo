#!/bin/bash
set -um

[ $# -le 1 ] || { echo "usage: test-random.sh [<seed>]" >&2; exit 2; }
seed=${1:-5}
parts=8
root=$(git rev-parse --show-toplevel) || exit 2
cd "$root" || exit 2
source scripts/programs.sh || exit 2
for tool in cargo rustc go gofmt; do
	command -v "$tool" >/dev/null || { echo "test-random: $tool not found" >&2; exit 2; }
done
cargo build --quiet --bin aurugo --example random_programs || exit 2

results_of_rust() {
	cp -r "$1/source" "$1/rust" || return 2
	cp tests/random/run.rs "$1/rust/" || return 2
	sed -i 's/^    traced$/    crate::traced(call, traced)/' "$1/rust/sample.rs" || return 2
	cat "$1/source/shown.rs" >>"$1/rust/sample.rs" || return 2
	rustc --edition 2024 --cap-lints allow -C overflow-checks=on -o "$1/rust/run" "$1/rust/run.rs" || return 2
	limited "$1/rust/run" >"$1/expected.txt" || return 2
	grep -q '^  call ' "$1/expected.txt" || { echo "test-random: the Rust program shows no calls"; return 2; }
}

results_of_go() {
	mkdir -p "$1/go/sample" || return 2
	if ! limited "$work/aurugo" "$1/source/sample.rs" "$1/go/sample"; then
		echo "FAIL aurugo rejects a random program"
		return 1
	fi
	[ -e "$1/go/sample/sample.go" ] || { echo "FAIL aurugo writes no Go file for a random program"; return 1; }
	if ! unformatted=$(gofmt -d "$1/go/sample" 2>&1) || [ -n "$unformatted" ]; then
		echo "FAIL gofmt rejects or changes the output"
		echo "$unformatted"
		return 1
	fi
	cp tests/random/run.go "$1/source/calls.go" "$1/go/" || return 2
	cp tests/random/trace.go "$1/source/shown.go" "$1/go/sample/" || return 2
	printf 'module fixture\n\ngo 1.27\n' >"$1/go/go.mod" || return 2
	sed -i 's/^\treturn traced$/\treturn Traced(call, traced)/' "$1/go/sample/sample.go" || return 2
	if ! { GOGC=400 go build -C "$1/go" -ldflags='-s -w' -gcflags='fixture/...=-l -dwarf=false' -o run . && limited "$1/go/run" >"$1/actual.txt"; }; then
		echo "FAIL the Go program does not build or run"
		return 1
	fi
}

compare() {
	mkdir -p "$1/source" || return 2
	limited "$work/random_programs" "$1/source" "$seed" "$2" "$parts" || return 2
	results_of_rust "$1" &
	rust=$!
	results_of_go "$1" &
	go=$!
	wait "$rust"
	rust=$?
	wait "$go"
	go=$?
	[ "$rust" -eq 0 ] || return "$rust"
	[ "$go" -eq 0 ] || return "$go"
	if ! diff --text -U 5 "$1/expected.txt" "$1/actual.txt"; then
		echo "FAIL Go gives other results or another order of calls than rustc"
		return 1
	fi
}

stop() {
	for program in $(jobs -pr); do
		kill -- "-$program"
	done
	wait
	rm -rf "$work"
}

work=$(mktemp -d) || exit 2
programs=()
trap stop EXIT
trap 'exit 2' INT TERM
take target/debug/aurugo target/debug/examples/random_programs
scripts/go-cache.sh "$work/go-build" || exit 2
export GOCACHE="$work/go-build"
for ((part = 0; part < parts; part++)); do
	compare "$work/$part" "$part" >"$work/$part.txt" 2>&1 &
	programs+=($!)
done
result=0
for ((part = 0; part < parts; part++)); do
	wait "${programs[$part]}"
	status=$?
	[ "$status" -eq 0 ] && continue
	echo "test-random: program $part of seed $seed:"
	cat "$work/$part.txt" || exit 2
	[ "$status" -eq 1 ] || status=2
	[ "$result" -ge "$status" ] || result=$status
done
exit $result
