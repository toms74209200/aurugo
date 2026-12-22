#!/bin/bash
set -u

root=$(git rev-parse --show-toplevel) || exit 2
cd "$root" || exit 2
command -v cargo >/dev/null || { echo "test-cli: cargo not found" >&2; exit 2; }
cargo build --quiet || exit 2
aurugo="$root/target/debug/aurugo"
work=$(mktemp -d) || exit 2
trap 'rm -rf "$work"' EXIT
cd "$work" || exit 2

result=0
fail() {
	echo "FAIL $1"
	result=1
}

expect() {
	local name=$1 status=$2 stderr=$3
	shift 3
	"$aurugo" "$@" >stdout.txt 2>stderr.txt
	local actual=$?
	[ "$actual" -eq "$status" ] || fail "$name: exit status $actual, expected $status"
	[ ! -s stdout.txt ] || fail "$name: standard output is not empty: $(<stdout.txt)"
	[ "$(<stderr.txt)" = "$stderr" ] || fail "$name: standard error is \"$(<stderr.txt)\", expected \"$stderr\""
}

usage='usage: aurugo <file.rs> <outdir>
the last part of <outdir> names the Go package: lowercase letters and digits, not a Go keyword'

printf 'pub fn is_zero(a: u8) -> bool {\n    a == 0\n}\n' >supported.rs || exit 2
cp supported.rs $'a\xff.rs' || exit 2
calculation=$(printf ' * a%.0s' {1..256})$(printf ' + a%.0s' {1..256})
condition=$(printf ' && b%.0s' {1..256})$(printf ' || b%.0s' {1..256})
tallest=a
for _ in {1..127}; do
	tallest="count($tallest$calculation == a$condition)"
done
printf 'fn count(b: bool) -> u8 {\n    1\n}\nfn tallest(a: u8, b: bool) -> u8 {\n    %s\n}\n' "$tallest" >tallest.rs || exit 2
printf 'not a directory\n' >occupied || exit 2
mkdir -p blocked/supported.go || exit 2

expect "no argument" 2 "$usage"
expect "one argument" 2 "$usage" supported.rs
expect "three arguments" 2 "$usage" supported.rs out extra
expect "invalid package name" 2 "$usage" supported.rs Out
[ ! -e Out ] || fail "invalid package name: the output directory is created"

expect "missing file" 1 "missing.rs: No such file or directory (os error 2)" missing.rs out
[ ! -e out ] || fail "missing file: the output directory is created"

expect "output directory below a file" 1 "supported.rs: Not a directory (os error 20)" supported.rs occupied/out
expect "output file taken by a directory" 1 "supported.rs: Is a directory (os error 21)" supported.rs blocked

expect "supported file" 0 "" supported.rs new/nested
[ -s new/nested/supported.go ] || fail "supported file: no Go file is written"
expect "file name outside Unicode" 0 "" $'a\xff.rs' new/nested
[ -s new/nested/$'a\xff.go' ] || fail "file name outside Unicode: no Go file is written"
expect "missing file with a name outside Unicode" 1 "missing"$'\xef\xbf\xbd'".rs: No such file or directory (os error 2)" $'missing\xff.rs' new/nested
expect "package name outside Unicode" 2 "$usage" supported.rs $'out\xff'
[ ! -e $'out\xff' ] || fail "package name outside Unicode: the output directory is created"
expect "tallest expression within the limits" 0 "" tallest.rs new/nested

exit $result
