#!/bin/bash
set -u

root=$(git rev-parse --show-toplevel) || exit 2
cd "$root" || exit 2
for tool in cargo rustc go gofmt; do
	command -v "$tool" >/dev/null || { echo "test-behavior: $tool not found" >&2; exit 2; }
done
cargo build --quiet || exit 2
work=$(mktemp -d) || exit 2
trap 'wait; rm -rf "$work"' EXIT
scripts/go-cache.sh "$work/go-build" || exit 2
export GOCACHE="$work/go-build"
result=0
for fixture in tests/fixtures/*/; do
	name=$(basename "$fixture")
	dir="$work/$name"
	mkdir -p "$dir/sample" || exit 2
	cp "$fixture/main.go" "$dir/" || exit 2
	printf 'module fixture\n\ngo 1.27\n' >"$dir/go.mod" || exit 2
	rustc --edition 2024 -A warnings -C overflow-checks=on -o "$dir/expected" "$fixture/main.rs" &
	compiling=$!
	roots=("$fixture/sample.rs")
	[ -e "$fixture/sample.rs" ] || roots=("$fixture"/part_*.rs)
	for source in "${roots[@]}" "${roots[0]}"; do
		if ! target/debug/aurugo "$source" "$dir/sample"; then
			echo "FAIL $name: aurugo rejects the fixture"
			result=1
			wait "$compiling" || exit 2
			continue 2
		fi
	done
	if ! unformatted=$(gofmt -d "$dir/sample" 2>&1) || [ -n "$unformatted" ]; then
		echo "FAIL $name: gofmt rejects or changes the output"
		echo "$unformatted"
		result=1
	fi
	go build -C "$dir" -ldflags='-s -w' -o actual . 2>"$dir/actual_errors.txt"
	built=$?
	wait "$compiling" || exit 2
	"$dir/expected" >"$dir/expected.txt" 2>"$dir/expected_errors.txt" || exit 2
	[ -s "$dir/expected.txt" ] || { echo "test-behavior: $name prints nothing" >&2; exit 2; }
	if ! { [ "$built" -eq 0 ] && "$dir/actual" >"$dir/actual.txt" 2>"$dir/actual_errors.txt"; }; then
		echo "FAIL $name: the Go program does not build or run"
		cat "$dir/actual_errors.txt"
		result=1
	elif ! diff -u "$dir/expected.txt" "$dir/actual.txt"; then
		echo "FAIL $name: Go gives other results than rustc"
		result=1
	elif ! diff -u "$dir/expected_errors.txt" "$dir/actual_errors.txt"; then
		echo "FAIL $name: Go writes other errors than rustc"
		result=1
	fi
done
for source in tests/refusals/*.rs; do
	name=$(basename "$source" .rs)
	expected=$(<"${source%.rs}.txt") || exit 2
	message=$(target/debug/aurugo "$source" "$work/refused" 2>&1)
	status=$?
	[ "$status" -eq 1 ] || { echo "FAIL $name: exit status $status, expected 1"; result=1; }
	[ "$message" = "$source: $expected" ] || { echo "FAIL $name: \"$message\", expected \"$source: $expected\""; result=1; }
	[ ! -e "$work/refused" ] || { echo "FAIL $name: aurugo writes output for a refused source"; exit 1; }
done
platforms=$(sed -n 's/^\t"\(.*\)": *true,$/\1/p' "$(go env GOROOT)/src/internal/syslist/syslist.go") || exit 2
[ -n "$platforms" ] || { echo "test-behavior: Go lists no system or architecture" >&2; exit 2; }
for platform in $platforms; do
	target/debug/aurugo "$work/a_$platform.rs" "$work/refused" 2>/dev/null
	[ $? -eq 2 ] || { echo "FAIL a_$platform.rs: aurugo accepts a file that Go builds only for $platform"; result=1; }
done
scripts/characters.sh >"$work/characters.rs" || exit 2
if ! diff "$work/characters.rs" src/characters.rs >/dev/null; then
	echo "FAIL characters: src/characters.rs differs from what scripts/characters.sh makes of the tables of Go"
	result=1
fi
exit $result
