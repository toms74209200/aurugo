#!/bin/bash
set -u

root=$(git rev-parse --show-toplevel) || exit 2
cd "$root" || exit 2
for tool in cargo python3; do
	command -v "$tool" >/dev/null || { echo "test-cli: $tool not found" >&2; exit 2; }
done
cargo build --quiet || exit 2
aurugo="$root/target/debug/aurugo"
work=$(mktemp -d) || exit 2
trap 'rm -rf "$work"' EXIT
trap 'exit 2' INT TERM
cd "$work" || exit 2

result=0
fail() {
	echo "FAIL $1"
	result=1
}

expect() {
	local name=$1 status=$2 stderr=$3
	shift 3
	"$root/scripts/limit.sh" "$aurugo" "$@" >stdout.txt 2>stderr.txt
	local actual=$?
	[ "$actual" -eq "$status" ] || fail "$name: exit status $actual, expected $status"
	[ "$(<stderr.txt)" = "$stderr" ] || fail "$name: standard error is \"$(<stderr.txt)\", expected \"$stderr\""
	[ ! -s stdout.txt ] || fail "$name: standard output is not empty: $(<stdout.txt)"
	[ "$actual" -ne 124 ] || exit "$result"
}

contents() {
	find "$1" -printf '%P %y %l %i %T@\n' | sort || exit 2
	find "$1" -type f -exec cksum {} + | sort || exit 2
}

refuse() {
	local name=$1 stderr=$2 directory=$4 before
	before=$(contents "$directory") || exit 2
	expect "$name" 1 "$stderr" "$3" "$directory"
	[ "$(contents "$directory")" = "$before" ] || fail "$name: the output directory is changed"
}

usage='usage: aurugo <file.rs> <outdir>
the last part of <outdir> names the Go package: lowercase letters and digits, not a Go keyword, `main` or `documentation`'

printf 'pub fn is_zero(a: u8) -> bool {\n    a == 0\n}\n' >supported.rs || exit 2
cp supported.rs $'a\xff.rs' || exit 2
cp supported.rs supported.v1.rs || exit 2
repeat() {
	local copies
	printf -v copies '%*s' "$2" ''
	printf '%s' "${copies// /"$1"}"
}

calls="$(repeat 'larger(a, ' 1023)a$(repeat ')' 1023)"
printf 'fn larger(a: u8, b: u8) -> u8 {\n    a\n}\nfn tallest(a: u8) -> u8 {\n    %s\n}\n' "$calls" >tallest.rs || exit 2
sum=$(repeat ' + a' 340)
printf 'fn sums(a: u8) -> u8 {\n    sums(sums(sums(a)%s)%s)%s\n}\n' "$sum" "$sum" "$sum" >sums.rs || exit 2
operators="$(repeat 'b || b && a == a + a * count(' 1024)b$(repeat ')' 1024)"
printf 'fn count(b: bool) -> u8 {\n    1\n}\nfn deeper(a: u8, b: bool) -> bool {\n    %s\n}\n' "$operators" >deeper.rs || exit 2
blocks="$(repeat 'larger(a, { let b = ' 511)a$(repeat '; b })' 511)"
printf 'fn larger(a: u8, b: u8) -> u8 {\n    a\n}\nfn blocks(a: u8) -> u8 {\n    %s\n}\n' "$blocks" >blocks.rs || exit 2
borrows="$(repeat 'same(&' 340)a$(repeat '.to_string())' 340)"
printf 'fn same(a: &str) -> &str {\n    a\n}\nfn borrows(a: &str) -> &str {\n    %s\n}\n' "$borrows" >borrows.rs || exit 2
printf 'fn methods(a: &str) -> String {\n    a%s\n}\n' "$(repeat '.to_string()' 1022)" >methods.rs || exit 2
point='struct Point {
    x: bool,
    y: u8,
}'
literals="$(repeat 'Point { y, x: ' 511)b$(repeat ' }.x' 511)"
printf '%s\nfn literals(y: u8, b: bool) -> bool {\n    %s\n}\n' "$point" "$literals" >literals.rs || exit 2
conditions="$(repeat 'b || b && y == y + y && Point { y, x: ' 1024)b$(repeat ' }.x' 1024)"
printf '%s\nfn conditions(y: u8, b: bool) -> bool {\n    %s\n}\n' "$point" "$conditions" >conditions.rs || exit 2
arms="$(repeat 'match a { 0 => 1, b => ' 1023)a$(repeat ' }' 1023)"
printf 'fn arms(a: u8) -> u8 {\n    %s\n}\n' "$arms" >arms.rs || exit 2
subjects="$(repeat 'larger(a, match match a { b => ' 340)a$(repeat ' } { 0 => 1, b => b })' 340)"
printf 'fn larger(a: u8, b: u8) -> u8 {\n    a\n}\nfn subjects(a: u8) -> u8 {\n    %s\n}\n' "$subjects" >subjects.rs || exit 2
ranges="$(repeat 'for i in 1..=a { ' 1021)a = i;$(repeat ' }' 1021)"
printf 'fn ranges(mut a: u8) {\n    %s\n}\n' "$ranges" >ranges.rs || exit 2
while_blocks="$(repeat 'while { ' 510)a = 1; a$(repeat ' == 1 } {} a' 510)"
printf 'fn turns(mut a: u8) -> u8 {\n    %s\n}\n' "$while_blocks" >while-blocks.rs || exit 2
breaks="$(repeat 'loop { break a + ' 341)a$(repeat ' }' 341)"
printf 'fn breaks(a: u8) -> u8 {\n    %s\n}\n' "$breaks" >breaks.rs || exit 2
returns="$(repeat 'return a + { if a == 1 { ' 255)a$(repeat ' } else { 1 } }' 255)"
printf 'fn returns(a: u8) -> u8 {\n    %s\n}\n' "$returns" >returns.rs || exit 2
changes="$(repeat 'a += { ' 341)a$(repeat '; a }' 341)"
printf 'fn changes(mut a: u8) -> u8 {\n    %s; a\n}\n' "$changes" >changes.rs || exit 2
pushes="$(repeat 'v.push({ ' 340)$(repeat 'v[0] });' 340)"
printf 'fn pushes(mut v: Vec<u8>) {\n    %s\n}\n' "$pushes" >pushes.rs || exit 2
indexes="$(repeat 'v[' 511)0$(repeat ']' 511)"
printf 'fn indexes(v: &[usize]) -> usize {\n    %s\n}\n' "$indexes" >indexes.rs || exit 2
chain="enum Chain {
    End,
    Link(&'static Chain, u8),
}"
patterns="$(repeat 'Chain::End | Chain::Link(' 1021)Chain::Link(_, b)$(repeat ', _)' 1021)"
printf '%s\nfn patterns(chain: &Chain) -> u8 {\n    match chain { %s => 1, _ => 2 }\n}\n' "$chain" "${patterns//Link(_, b)/End}" >patterns.rs || exit 2
bindings="$(repeat 'Chain::Link(' 1021)Chain::Link(_, b)$(repeat ', _)' 1021)"
printf '%s\nfn bindings(chain: &Chain) -> u8 {\n    match chain { %s => *b, _ => 2 }\n}\n' "$chain" "$bindings" >bindings.rs || exit 2
printf '%s\nfn deeper(chain: &Chain) -> u8 {\n    match chain { Chain::Link(%s, _) => *b, _ => 2 }\n}\n' "$chain" "$bindings" >deeper-pattern.rs || exit 2
counter='struct Counter {
    n: u8,
}
impl Counter {
    fn add(&mut self, a: u8) -> u8 {
        self.n = a; a
    }
}'
receivers="$(repeat 'c.add({ c.n + ' 255)c.n$(repeat ' })' 255)"
printf '%s\nfn receivers(mut c: Counter) -> u8 {\n    %s\n}\n' "$counter" "$receivers" >receivers.rs || exit 2
else_ifs="$(repeat ' else if a == b { b }' 1021)"
printf 'fn ladder(a: u8, b: u8) -> u8 {\n    if a == 1 { a }%s else { 1 }\n}\n' "$else_ifs" >ladder.rs || exit 2
else_ifs="$(repeat ' else if { let c = b; a == c } { b }' 1020)"
printf 'fn blocks(a: u8, b: u8) -> u8 {\n    if a == 1 { a }%s else { 1 }\n}\n' "$else_ifs" >ladder-of-blocks.rs || exit 2
printf 'struct S%d {\n    a: S%d,\n}\n' $(seq 1 20000 | awk '{ print $1, $1 + 1 }') >structs.rs || exit 2
printf 'struct S20001 {}\n' >>structs.rs || exit 2
printf 'not a directory\n' >occupied || exit 2
mkdir -p blocked/supported.go || exit 2

expect "no argument" 2 "$usage"
expect "one argument" 2 "$usage" supported.rs
expect "three arguments" 2 "$usage" supported.rs out extra
expect "invalid package name" 2 "$usage" supported.rs Out
[ ! -e Out ] || fail "invalid package name: the output directory is created"
expect "package name of a program" 2 "$usage" supported.rs out/main
expect "file name that Go leaves out" 2 "Go does not always build \`supported_test.go\`: its name ends in \`_test\`
$usage" supported_test.rs out

mkdir -p files/twice files/shapes || exit 2
printf 'mod shapes;\nmod area;\n' >files/main.rs || exit 2
printf 'pub struct Area {}\n\nmod lines;\n' >files/shapes/mod.rs || exit 2
printf '\npub fn f() -> u128 {}\n' >files/shapes/lines.rs || exit 2
printf '\npub fn area() {}\n' >files/area.rs || exit 2
printf 'mod shapes;\nmod gone;\n' >files/lost.rs || exit 2
printf 'mod twice;\n' >files/double.rs || exit 2
printf '' | tee files/twice.rs >files/twice/mod.rs || exit 2
printf 'mod a { mod taken; }\n' >files/taken.rs || exit 2
mkdir -p files/a/taken.rs || exit 2

expect "unsupported file of a module" 1 "files/shapes/lines.rs: line 2: unsupported: type \`u128\`" files/main.rs out
printf '' >files/shapes/lines.rs || exit 2
expect "items of two files with one Go name" 1 "files/area.rs: line 2: unsupported: second item named in Go \`Area\`; the first is in files/shapes/mod.rs: line 1" files/main.rs out
expect "module without a file" 1 "files/lost.rs: line 2: unsupported: module without a file \`gone\`" files/lost.rs out
expect "module with two files" 1 "files/double.rs: line 1: unsupported: module with two files \`twice\`" files/double.rs out
expect "file of a module that is a directory" 1 "files/a/taken.rs: Is a directory (os error 21)" files/taken.rs out
[ ! -e out ] || fail "refused modules: the output directory is created"

expect "missing file" 1 "missing.rs: No such file or directory (os error 2)" missing.rs out
[ ! -e out ] || fail "missing file: the output directory is created"

expect "output directory below a file" 1 "supported.rs: Not a directory (os error 20)" supported.rs occupied/out
unmarked='without a mark of aurugo; remove it to let aurugo write its own'
refuse "output file taken by a directory" "supported.rs: \`supported.go\` is to be generated from \"../supported.rs\", but the output directory has one $unmarked" supported.rs blocked
mkdir -p long/out || exit 2
long="long/$(repeat ./ 2033)out"
expect "output directory before a failure" 0 "" supported.rs long/out
before=$(ls -Ai long/out && cksum long/out/*) || exit 2
expect "output directory with a path too long for a new file" 1 "supported.rs: File name too long (os error 36)" supported.rs "$long"
[ "$(ls -Ai long/out && cksum long/out/*)" = "$before" ] || fail "output directory with a path too long for a new file: the files are changed: $(ls -A long/out)"

expect "supported file" 0 "" supported.rs new/nested
[ "$(ls -A new/nested)" = supported.go ] || fail "supported file: the files are $(ls -A new/nested)"
expect "file name with a dot" 0 "" supported.v1.rs new/nested
[ -s new/nested/supported.v1.go ] || fail "file name with a dot: the Go file is not named after all of it"
expect "file name outside Unicode" 0 "" $'a\xff.rs' new/nested
[ -s new/nested/$'a\xff.go' ] || fail "file name outside Unicode: no Go file is written"
expect "missing file with a name outside Unicode" 1 "missing"$'\xef\xbf\xbd'".rs: No such file or directory (os error 2)" $'missing\xff.rs' new/nested
expect "package name outside Unicode" 2 "$usage" supported.rs $'out\xff'
[ ! -e $'out\xff' ] || fail "package name outside Unicode: the output directory is created"
expect "tallest expression within the limit" 0 "" tallest.rs new/nested
expect "long sums in calls within the limit" 0 "" sums.rs new/nested
expect "blocks in calls within the limit" 0 "" blocks.rs new/nested
expect "borrows with methods within the limit" 0 "" borrows.rs new/nested
expect "chain of methods within the limit" 0 "" methods.rs new/nested
expect "long chain of structs inside each other" 0 "" structs.rs new/nested
expect "struct literals with fields within the limit" 0 "" literals.rs new/nested
expect "matches in arms within the limit" 0 "" arms.rs new/nested
expect "matches on matches within the limit" 0 "" subjects.rs new/nested
expect "loops in loops within the limit" 0 "" ranges.rs new/nested
expect "loops in conditions within the limit" 0 "" while-blocks.rs new/nested
expect "values of breaks within the limit" 0 "" breaks.rs new/nested
expect "values of returns within the limit" 0 "" returns.rs new/nested
expect "changes in changes within the limit" 0 "" changes.rs new/nested
expect "changes in arguments of changes within the limit" 0 "" pushes.rs new/nested
expect "indexes in indexes within the limit" 0 "" indexes.rs new/nested
expect "changing methods in arguments within the limit" 0 "" receivers.rs new/nested
expect "long ladder within the limit" 0 "" ladder.rs new/nested
! grep -q $'^\t\t\t' new/nested/ladder.go || fail "long ladder within the limit: its branches are indented one inside the other"
expect "long ladder of blocks within the limit" 0 "" ladder-of-blocks.rs new/nested
expect "patterns with alternatives within the limit" 0 "" patterns.rs new/nested
expect "patterns with a binding within the limit" 0 "" bindings.rs new/nested
expect "pattern above the limit" 1 "deeper-pattern.rs: line 6: unsupported: \`_\`, expected less nesting" deeper-pattern.rs new/nested
expect "struct literals above the limit" 1 "conditions.rs: line 6: unsupported: \`==\`, expected a shorter expression" conditions.rs new/nested
expect "expression above the limit" 1 "deeper.rs: line 5: unsupported: \`b\`, expected less nesting" deeper.rs new/nested

quarter_of_stack=262144
for source in tallest.rs sums.rs blocks.rs borrows.rs methods.rs literals.rs conditions.rs structs.rs deeper.rs arms.rs subjects.rs patterns.rs bindings.rs ranges.rs while-blocks.rs breaks.rs returns.rs changes.rs pushes.rs indexes.rs receivers.rs ladder.rs ladder-of-blocks.rs; do
	peak=$(python3 -I -c '
import resource, subprocess, sys
ended = subprocess.run(sys.argv[1:], stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
if ended.returncode == 124:
    sys.exit(ended.stderr.decode(errors="replace"))
print(resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)
' "$root/scripts/limit.sh" "$aurugo" "$source" new/nested) || exit 2
	[ "$peak" -le "$quarter_of_stack" ] || fail "$source: needs $peak KiB of memory, at most $quarter_of_stack expected"
done

exit $result
