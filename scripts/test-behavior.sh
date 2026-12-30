#!/bin/bash
set -u

root=$(git rev-parse --show-toplevel) || exit 2
cd "$root" || exit 2
source scripts/programs.sh || exit 2
for tool in cargo rustc go gofmt; do
	command -v "$tool" >/dev/null || { echo "test-behavior: $tool not found" >&2; exit 2; }
done
cargo build --quiet || exit 2
work=$(mktemp -d) || exit 2
trap 'wait; rm -rf "$work"' EXIT
trap 'exit 2' INT TERM
take target/debug/aurugo
scripts/go-cache.sh "$work/go-build" || exit 2
export GOCACHE="$work/go-build"
touch "$work/library_cached" || exit 2
# not in a Go module: rustc removes directories next to its output, and go vet fails when one vanishes
mkdir "$work/rust" || exit 2
result=0
panicked=101
declare -A vetting
# to be called when what is vetted is compared too and no go build runs
remove_vetted() {
	local name
	for name in "${!vetting[@]}"; do
		if ! wait "${vetting[$name]}"; then
			echo "FAIL $name: go vet reports the Go"
			cat "$work/$name/vet.txt" || exit 2
			result=1
		fi
		rm -r "${work:?}/$name" || exit 2
	done
	vetting=()
	# what the cache got after the library is of no use to another package
	find "$GOCACHE" -type f -newer "$work/library_cached" -delete || exit 2
}
for fixture in tests/fixtures/*/; do
	name=$(basename "$fixture")
	dir="$work/$name"
	mkdir -p "$dir/sample" || exit 2
	cp "$fixture/main.go" "$dir/" || exit 2
	printf 'module fixture\n\ngo 1.27\n' >"$dir/go.mod" || exit 2
	rustc --edition 2024 -A warnings -C overflow-checks=on -o "$work/rust/expected" "$fixture/main.rs" &
	compiling=$!
	roots=("$fixture/sample.rs")
	[ -e "$fixture/sample.rs" ] || roots=("$fixture"/part_*.rs)
	for source in "${roots[@]}" "${roots[0]}"; do
		limited "$work/aurugo" "$source" "$dir/sample"
		status=$?
		if [ "$status" -ne 0 ]; then
			echo "FAIL $name: aurugo rejects the fixture"
			result=1
			[ "$status" -ne 124 ] || exit "$result"
			wait "$compiling" || exit 2
			continue 2
		fi
	done
	if ! unformatted=$(gofmt -d "$dir/sample" 2>&1) || [ -n "$unformatted" ]; then
		echo "FAIL $name: gofmt rejects or changes the output"
		echo "$unformatted"
		result=1
	fi
	remove_vetted
	go build -C "$dir" -ldflags='-s -w' -o actual . 2>"$dir/actual_errors.txt"
	built=$?
	go vet -C "$dir" ./... >"$dir/vet.txt" 2>&1 &
	vetting[$name]=$!
	wait "$compiling" || exit 2
	if ! limited "$work/rust/expected" >"$dir/expected.txt" 2>"$dir/expected_errors.txt"; then
		cat "$dir/expected_errors.txt" >&2
		exit 2
	fi
	[ -s "$dir/expected.txt" ] || { echo "test-behavior: $name prints nothing" >&2; exit 2; }
	[ "$built" -eq 0 ] && limited "$dir/actual" >"$dir/actual.txt" 2>"$dir/actual_errors.txt"
	status=$?
	if [ "$status" -ne 0 ]; then
		echo "FAIL $name: the Go program does not build or run"
		cat "$dir/actual_errors.txt"
		result=1
		[ "$status" -ne 124 ] || exit "$result"
	elif ! diff -u "$dir/expected.txt" "$dir/actual.txt"; then
		echo "FAIL $name: Go gives other results than rustc"
		result=1
	elif ! diff -u "$dir/expected_errors.txt" "$dir/actual_errors.txt"; then
		echo "FAIL $name: Go writes other errors than rustc"
		result=1
	fi
done
for program in tests/programs/*/; do
	name=$(basename "$program")
	dir="$work/program-$name"
	mkdir "$dir" || exit 2
	printf 'module program\n\ngo 1.27\n' >"$dir/go.mod" || exit 2
	rustc --edition 2024 -A warnings -C overflow-checks=on -o "$work/rust/expected" "$program/main.rs" &
	compiling=$!
	limited "$work/aurugo" "$program/main.rs" "$dir/My-Program"
	status=$?
	wait "$compiling" || exit 2
	if [ "$status" -ne 0 ]; then
		echo "FAIL $name: aurugo rejects the program"
		result=1
		[ "$status" -ne 124 ] || exit "$result"
		continue
	fi
	if ! unformatted=$(gofmt -d "$dir/My-Program" 2>&1) || [ -n "$unformatted" ]; then
		echo "FAIL $name: gofmt rejects or changes the output"
		echo "$unformatted"
		result=1
	fi
	remove_vetted
	if ! go build -C "$dir" -ldflags='-s -w' -o actual ./My-Program; then
		echo "FAIL $name: the Go program does not build"
		result=1
		continue
	fi
	go vet -C "$dir" ./... >"$dir/vet.txt" 2>&1 &
	vetting[program-$name]=$!
	runs=0
	while read -ra arguments; do
		runs=$((runs + 1))
		run="$name ${arguments[*]}"
		arguments=("${arguments[@]@E}")
		limited "$work/rust/expected" "${arguments[@]}" >"$dir/expected.txt" 2>"$dir/expected_errors.txt"
		expected=$?
		[ "$expected" -ne 124 ] || { cat "$dir/expected_errors.txt" >&2; exit 2; }
		limited "$dir/actual" "${arguments[@]}" >"$dir/actual.txt" 2>"$dir/actual_errors.txt"
		status=$?
		if ! diff -u "$dir/expected.txt" "$dir/actual.txt"; then
			echo "FAIL $run: Go gives other results than rustc"
			result=1
		fi
		if [ "$expected" -eq "$panicked" ]; then
			[ "$status" -ne 0 ] || { echo "FAIL $run: Go succeeds where Rust panics"; result=1; }
		else
			[ "$status" -eq "$expected" ] || { echo "FAIL $run: exit status $status, expected $expected"; result=1; }
			if ! diff -u "$dir/expected_errors.txt" "$dir/actual_errors.txt"; then
				echo "FAIL $run: Go writes other errors than rustc"
				result=1
			fi
		fi
		[ "$status" -ne 124 ] || exit "$result"
	done <"$program/arguments.txt"
	[ "$runs" -gt 0 ] || { echo "test-behavior: $name has no runs" >&2; exit 2; }
done
remove_vetted
for source in tests/refusals/*.rs; do
	name=$(basename "$source" .rs)
	expected=$(<"${source%.rs}.txt") || exit 2
	limited "$work/aurugo" "$source" "$work/refused" >"$work/output.txt" 2>"$work/errors.txt"
	status=$?
	message=$(cat "$work/errors.txt" "$work/output.txt") || exit 2
	[ "$status" -eq 1 ] || { echo "FAIL $name: exit status $status, expected 1"; result=1; }
	[ "$message" = "$source: $expected" ] || { echo "FAIL $name: \"$message\", expected \"$source: $expected\""; result=1; }
	[ "$status" -ne 124 ] || exit "$result"
	[ ! -e "$work/refused" ] || { echo "FAIL $name: aurugo writes output for a refused source"; exit 1; }
done
platforms=$(sed -n 's/^\t"\(.*\)": *true,$/\1/p' "$(go env GOROOT)/src/internal/syslist/syslist.go") || exit 2
[ -n "$platforms" ] || { echo "test-behavior: Go lists no system or architecture" >&2; exit 2; }
for platform in $platforms; do
	limited "$work/aurugo" "$work/a_$platform.rs" "$work/refused" >"$work/output.txt" 2>"$work/errors.txt"
	status=$?
	message=$(cat "$work/errors.txt" "$work/output.txt") || exit 2
	[ "$status" -eq 2 ] || { echo "FAIL a_$platform.rs: aurugo accepts a file that Go builds only for $platform: $message"; result=1; }
	[ "$status" -ne 124 ] || exit "$result"
done
scripts/characters.sh >"$work/characters.rs" || exit 2
if ! diff "$work/characters.rs" src/characters.rs >/dev/null; then
	echo "FAIL characters: src/characters.rs differs from what scripts/characters.sh makes of the tables of Go and Rust"
	result=1
fi
exit $result
