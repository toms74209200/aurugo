#!/bin/bash
set -u

root=$(git rev-parse --show-toplevel) || exit 2
cd "$root" || exit 2
source scripts/programs.sh || exit 2
for tool in cargo rustc python3; do
	command -v "$tool" >/dev/null || { echo "test-cli: $tool not found" >&2; exit 2; }
done
cargo build --quiet || exit 2
work=$(mktemp -d) || exit 2
aurugo="$work/aurugo"
trap 'rm -rf "$work"' EXIT
trap 'exit 2' INT TERM
take target/debug/aurugo
cd "$work" || exit 2

result=0
fail() {
	echo "FAIL $1"
	result=1
}

expect() {
	local name=$1 status=$2 stderr=$3
	shift 3
	limited "$aurugo" "$@" >stdout.txt 2>stderr.txt
	local actual=$?
	[ "$actual" -eq "$status" ] || fail "$name: exit status $actual, expected $status"
	[ "$(<stderr.txt)" = "$stderr" ] || fail "$name: standard error is \"$(<stderr.txt)\", expected \"$stderr\""
	[ ! -s stdout.txt ] || fail "$name: standard output is not empty: $(<stdout.txt)"
	[ "$actual" -ne 124 ] || exit "$result"
}

checksums() {
	local found
	found=$(find "$1" -type f -exec cksum {} +) || exit 2
	sort <<<"$found" || exit 2
}

contents() {
	local found
	[ -d "$1" ] || { echo "no directory"; return; }
	found=$(find "$1" -printf '%P %y %l %i %T@\n') || exit 2
	sort <<<"$found" || exit 2
	checksums "$1"
}

refuse() {
	local name=$1 stderr=$2 directory=$4 before after
	before=$(contents "$directory") || exit 2
	expect "$name" 1 "$stderr" "$3" "$directory"
	after=$(contents "$directory") || exit 2
	[ "$after" = "$before" ] || fail "$name: the output directory is changed"
}

files() {
	local name=$1 directory=$2 actual
	shift 2
	[ -d "$directory" ] || { fail "$name: the output directory is missing"; return; }
	actual=$(ls -A "$directory") || exit 2
	[ "$actual" = "$(printf '%s\n' "$@")" ] || fail "$name: the files are $actual, expected $*"
}

needed() {
	local file
	for file in "$@"; do
		[ -e "$file" ] || { fail "$file: aurugo did not write it, and the cases that follow need it"; exit "$result"; }
	done
}

usage='usage: aurugo <file.rs> <outdir>
the last part of <outdir> names the Go package, unless <file.rs> has a `fn main`: lowercase letters and digits, not a Go keyword, `main` or `documentation`'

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
expect "no name for a package" 2 "$usage" supported.rs out/..
[ ! -e out ] || fail "no package name: the output directory is created"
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
refuse "output file taken by a directory" 'supported.rs: `supported.go` is to be generated from "../supported.rs", but the output directory has one without a mark of aurugo; remove it to let aurugo write its own' supported.rs blocked
mkdir -p long/out || exit 2
long="long/$(repeat ./ 2033)out"
expect "output directory before a failure" 0 "" supported.rs long/out
before=$(ls -Ai long/out && checksums long/out) || exit 2
expect "output directory with a path too long for a new file" 1 "supported.rs: File name too long (os error 36)" supported.rs "$long"
after=$(ls -Ai long/out && checksums long/out) || exit 2
[ "$after" = "$before" ] || fail "output directory with a path too long for a new file: the files are changed: $(ls -A long/out)"

expect "supported file" 0 "" supported.rs new/nested
[ "$(ls -A new/nested)" = supported.go ] || fail "supported file: the files are $(ls -A new/nested)"
expect "file name with a dot" 0 "" supported.v1.rs new/nested
[ -s new/nested/supported.v1.go ] || fail "file name with a dot: the Go file is not named after all of it"
expect "file name outside Unicode" 0 "" $'a\xff.rs' new/nested
[ -s new/nested/$'a\xff.go' ] || fail "file name outside Unicode: no Go file is written"
expect "missing file with a name outside Unicode" 1 "missing"$'\xef\xbf\xbd'".rs: No such file or directory (os error 2)" $'missing\xff.rs' new/nested
expect "package name outside Unicode" 2 "$usage" supported.rs $'out\xff'
[ ! -e $'out\xff' ] || fail "package name outside Unicode: the output directory is created"
printf 'mod other;\nfn main() { println!("{}", other::twice(1)); }\n' >program.rs || exit 2
printf 'pub fn twice(a: u8) -> u8 { a + a }\n' >other.rs || exit 2
for directory in My-Tool main func $'tool\xff' tool; do
	expect "program in $directory" 0 "" program.rs "programs/$directory"
	files "program in $directory" "programs/$directory" aurugo-add.go aurugo-integer.go other.go program.go
	! grep -Lx 'package main' "programs/$directory"/*.go | grep -q . || fail "program in $directory: a file is not of the package main"
done
mkdir -p programs/here || exit 2
cd programs/here || exit 2
expect "program in the working directory" 0 "" ../../program.rs .
files "program in the working directory" . aurugo-add.go aurugo-integer.go other.go program.go stderr.txt stdout.txt
cd ../.. || exit 2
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

mkdir -p runs/other runs/one runs/two || exit 2
printf 'mod util;\nmod only { pub fn g() {} }\nfn f(a: u8) -> u8 { a + 1 }\n' >runs/p1.rs || exit 2
printf 'mod util;\nfn h(a: u8) -> u8 { a + 2 }\n' >runs/p2.rs || exit 2
printf 'pub fn i() {}\n' >runs/util.rs || exit 2
printf 'mod b {}\n' >runs/a.rs || exit 2
printf 'fn j(a: u8) -> u8 { a + 3 }\n' >runs/b.rs || exit 2
printf 'fn k() {}\n' | tee runs/one/lib.rs >runs/two/lib.rs || exit 2
cd runs || exit 2

expect "first root of a directory" 0 "" p1.rs out/p
files "first root of a directory" out/p aurugo-add.go aurugo-integer.go only.go p1.go util.go
[ "$(head -n 3 out/p/util.go)" = '// Code generated by aurugo from module `util` of "../../p1.rs". DO NOT EDIT.

package p' ] || fail "first root of a directory: util.go starts with $(head -n 3 out/p/util.go)"
refuse "module of the name of a module of another root" 'p2.rs: `util.go` is to be generated from module `util` of "../../p2.rs", but the output directory has one generated from module `util` of "../../p1.rs" (paths as seen from there)' p2.rs out/p

expect "root with a module" 0 "" a.rs out/root
refuse "root of the name of a module of another root" 'b.rs: `b.go` is to be generated from "../../b.rs", but the output directory has one generated from module `b` of "../../a.rs" (paths as seen from there)' b.rs out/root
expect "root without modules" 0 "" b.rs out/module
refuse "module of the name of another root" 'a.rs: `b.go` is to be generated from module `b` of "../../a.rs", but the output directory has one generated from "../../b.rs" (paths as seen from there)' a.rs out/module

expect "root in one directory" 0 "" one/lib.rs out/lib
refuse "root of the same name in another directory" 'two/lib.rs: `lib.go` is to be generated from "../../two/lib.rs", but the output directory has one generated from "../../one/lib.rs" (paths as seen from there)' two/lib.rs out/lib
cd two || exit 2
refuse "root of the same name from another working directory" 'lib.rs: `lib.go` is to be generated from "../../two/lib.rs", but the output directory has one generated from "../../one/lib.rs" (paths as seen from there)' lib.rs ../out/lib
cd .. || exit 2

expect "second root of a directory" 0 "" b.rs out/p
needed out/p/only.go out/p/p1.go out/p/aurugo-add.go out/p/b.go
printf 'package p\n' >out/p/own.go || exit 2
printf 'notes\n' >out/p/notes.txt || exit 2
cp out/p/only.go out/p/copy.go || exit 2
ln -s only.go out/p/link.go || exit 2
mkdir out/p/kept.go || exit 2
printf 'edited\n' | tee -a out/p/p1.go >>out/p/aurugo-add.go || exit 2
others='(^| out/p/)(b|copy|kept|link|own|notes)\.(go|txt)( |$)'
before=$(contents out/p) || exit 2
before=$(grep -E "$others" <<<"$before") || exit 2
ln -s "$PWD" ../linked || exit 2
printf 'mod util;\nfn l(a: u8) -> u8 { a + 1 }\n' >p1.rs || exit 2
all=(aurugo-add.go aurugo-integer.go b.go copy.go kept.go link.go notes.txt own.go p1.go util.go)
expect "same root without one of its modules" 0 "" p1.rs out/p
files "same root without one of its modules" out/p "${all[@]}"
grep -q 'func L(' out/p/p1.go || fail "same root without one of its modules: its Go file is not replaced"
after=$(contents out/p) || exit 2
after=$(grep -E "$others" <<<"$after")
[ $? -le 1 ] || exit 2
[ "$after" = "$before" ] || fail "same root without one of its modules: a file of another origin is changed"
! grep -q edited out/p/p1.go out/p/aurugo-add.go || fail "same root without one of its modules: an edit is kept"
before=$(checksums out/p) || exit 2
for spelling in ./p1.rs "$PWD/p1.rs" one/../p1.rs ../linked/p1.rs; do
	expect "same root as $spelling" 0 "" "$spelling" out/p
done
cd other || exit 2
expect "same root from another working directory" 0 "" ../p1.rs ../../linked/out/p
cd .. || exit 2
after=$(checksums out/p) || exit 2
[ "$after" = "$before" ] || fail "same root in other spellings: the files are changed"
files "same root in other spellings" out/p "${all[@]}"

printf 'mod m;\nfn main() { m::n(); }\n' >main.rs || exit 2
printf 'pub fn n() {}\n' >m.rs || exit 2
refuse "program beside another root" 'main.rs: a program needs an output directory without other roots, but it has `b.go` generated from "../../b.rs" (paths as seen from there)' main.rs out/module
expect "program" 0 "" main.rs out/tool
refuse "other root beside a program" 'b.rs: a program needs an output directory without other roots, but it has `m.go` generated from module `m` of "../../main.rs" (paths as seen from there)' b.rs out/tool
cp main.rs again.rs || exit 2
refuse "second program" 'again.rs: `m.go` is to be generated from module `m` of "../../again.rs", but the output directory has one generated from module `m` of "../../main.rs" (paths as seen from there)' again.rs out/tool
printf 'fn main() {}\n' >again.rs || exit 2
refuse "second program without modules" 'again.rs: a program needs an output directory without other roots, but it has `m.go` generated from module `m` of "../../main.rs" (paths as seen from there)' again.rs out/tool
printf 'fn f(a: u8) -> u8 { a + 1 }\n' >again.rs || exit 2
expect "root before it is a program" 0 "" again.rs out/again
needed out/again/again.go
printf 'package again\n' >out/again/own.go || exit 2
printf 'fn main() {}\n' >again.rs || exit 2
expect "root that becomes a program" 0 "" again.rs out/again
files "root that becomes a program" out/again again.go own.go

needed out/module/b.go
mkdir -p out/plain out/empty out/bytes out/link out/dangling out/shared out/unreadable out/stale || exit 2
printf 'package plain\n' >out/plain/b.go || exit 2
refuse "Go file without a mark" 'b.rs: `b.go` is to be generated from "../../b.rs", but the output directory has one without a mark of aurugo; remove it to let aurugo write its own' b.rs out/plain
printf '' >out/empty/b.go || exit 2
refuse "empty file" 'b.rs: `b.go` is to be generated from "../../b.rs", but the output directory has one without a mark of aurugo; remove it to let aurugo write its own' b.rs out/empty
printf '\xff\n' >out/bytes/b.go || exit 2
refuse "file outside Unicode" 'b.rs: `b.go` is to be generated from "../../b.rs", but the output directory has one without a mark of aurugo; remove it to let aurugo write its own' b.rs out/bytes
sed 's/^package .*/package link/' out/module/b.go >target.go || exit 2
ln -s ../../target.go out/link/b.go || exit 2
refuse "link to a file with the mark" 'b.rs: `b.go` is to be generated from "../../b.rs", but the output directory has one without a mark of aurugo; remove it to let aurugo write its own' b.rs out/link
grep -q '^package link$' target.go || fail "link to a file with the mark: the file is changed"
ln -s ../../missing.go out/dangling/b.go || exit 2
refuse "link to a missing file" 'b.rs: `b.go` is to be generated from "../../b.rs", but the output directory has one without a mark of aurugo; remove it to let aurugo write its own' b.rs out/dangling
[ ! -e missing.go ] || fail "link to a missing file: the file is created"
printf 'package shared\n' >out/shared/aurugo-integer.go || exit 2
refuse "shared file without a mark" 'b.rs: `aurugo-integer.go` is to be generated for every file translated into this directory, but the output directory has one without a mark of aurugo; remove it to let aurugo write its own' b.rs out/shared

for place in unreadable/b.go stale/other.go; do
	name="file that cannot be read, $place"
	cp out/module/b.go "out/$place" || exit 2
	before=$(contents "out/${place%/*}") || exit 2
	chmod 000 "out/$place" || exit 2
	expect "$name" 1 "b.rs: out/$place: Permission denied (os error 13)" b.rs "out/${place%/*}"
	chmod 644 "out/$place" || exit 2
	after=$(contents "out/${place%/*}") || exit 2
	[ "$after" = "$before" ] || fail "$name: the output directory is changed"
done

mkdir lines $'lines\n' $'lines\xff' 'lines\n' || exit 2
first=''
for directory in lines $'lines\n' $'lines\xff' 'lines\n'; do
	cp one/lib.rs "$directory/lib.rs" || exit 2
	rm -rf out/lines || exit 2
	expect "path $directory" 0 "" "$directory/lib.rs" out/lines
	expect "path $directory again" 0 "" "$directory/lib.rs" out/lines
	first+=$(sed -n '1p;2{/./q1};3{/^package lines$/!q1}' out/lines/lib.go) || fail "path $directory: the mark is not one line"
	first+=$'\n'
done
[ "$first" = '// Code generated by aurugo from "../../lines/lib.rs". DO NOT EDIT.
// Code generated by aurugo from "../../lines\n/lib.rs". DO NOT EDIT.
// Code generated by aurugo from "../../lines\xff/lib.rs". DO NOT EDIT.
// Code generated by aurugo from "../../lines\\n/lib.rs". DO NOT EDIT.
' ] || fail "paths with other characters: the marks are $first"
cd .. || exit 2

quarter_of_stack=262144
for source in tallest.rs sums.rs blocks.rs borrows.rs methods.rs literals.rs conditions.rs structs.rs deeper.rs arms.rs subjects.rs patterns.rs bindings.rs ranges.rs while-blocks.rs breaks.rs returns.rs changes.rs pushes.rs indexes.rs receivers.rs ladder.rs ladder-of-blocks.rs; do
	finished python3 -I -c '
import resource, subprocess, sys
ended = subprocess.run(sys.argv[1:], stdout=subprocess.DEVNULL)
print(resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)
sys.exit(ended.returncode)
' "$root/scripts/limit.sh" "$aurugo" "$source" new/nested >peak.txt 2>stderr.txt
	[ $? -ne 124 ] || { fail "$source: $(<stderr.txt)"; exit "$result"; }
	peak=$(<peak.txt)
	[ -n "$peak" ] || { cat stderr.txt >&2; exit 2; }
	[ "$peak" -le "$quarter_of_stack" ] || fail "$source: needs $peak KiB of memory, at most $quarter_of_stack expected"
done

limited_ends() {
	local name=$1 status=$2 stdout=$3 stderr=$4 actual
	shift 4
	"$@" >stdout.txt 2>stderr.txt
	actual=$?
	[ "$actual" -eq "$status" ] || fail "limit.sh, $name: exit status $actual, expected $status"
	[ "$(<stdout.txt)" = "$stdout" ] || fail "limit.sh, $name: standard output is \"$(<stdout.txt)\", expected \"$stdout\""
	[ "$(<stderr.txt)" = "$stderr" ] || fail "limit.sh, $name: standard error is \"$(<stderr.txt)\", expected \"$stderr\""
}

limit="$root/scripts/limit.sh"
sed 's/^seconds=120$/seconds=1/' "$limit" >one-second.sh || exit 2
chmod +x one-second.sh || exit 2
mkdir temporary || exit 2
export TMPDIR="$work/temporary"
for status in 0 1 124 125 255; do
	limited_ends "exit $status" "$status" out err "$limit" sh -c "echo out; echo err >&2; exit $status"
done
for signal in 6 9 11 15; do
	limited_ends "signal $signal" $((128 + signal)) out err "$limit" sh -c "echo out; echo err >&2; kill -$signal \$\$"
done
limited_ends "standard input" 0 $'a\nb' "" "$limit" cat <<<$'a\nb'
limited_ends "closed standard input" 0 "" "" "$limit" sh -c '[ ! -e /proc/$$/fd/0 ]' <&-
limited_ends "closed standard error" 7 "" "" sh -c '"$1" sh -c "exit 7" 2>&-' sh "$limit"
limited_ends "own files" 0 "" "" "$limit" sh -c '[ ! -e /proc/$$/fd/3 ] && [ ! -e /proc/$$/fd/4 ]' 3>&- 4>&-
limited_ends "limits" 0 $'0\n2097152\n16384' "" "$limit" bash -c 'ulimit -c; ulimit -d; ulimit -f'
started=$SECONDS
limited_ends "time" 124 out "limit.sh: sh -c echo out; exec sleep 60 reached the limit of 1 seconds" ./one-second.sh sh -c 'echo out; exec sleep 60'
[ $((SECONDS - started)) -lt 30 ] || fail "limit.sh, time: the program is not killed"
limited_ends "child that holds the output" 5 "" "" "$limit" sh -c 'sleep 0.2 & exit 5'
limited_ends "child that outlives the program" 5 "" "" "$limit" sh -c 'sleep 60 5>&- & echo $! >child.txt; exit 5'
kill "$(<child.txt)" || fail "limit.sh, child that outlives the program: limit.sh waits for it"
echo unknown >unfinished.txt || exit 2
LIMIT_UNFINISHED=unfinished.txt limited_ends "missing program" 125 "" "limit.sh: prlimit: failed to execute ./missing: No such file or directory" "$limit" ./missing
[ "$(<unfinished.txt)" = "prlimit: failed to execute ./missing: No such file or directory" ] || fail "limit.sh, missing program: the reason is \"$(<unfinished.txt)\""
LIMIT_UNFINISHED=unfinished.txt limited_ends "program that ran" 255 "" "" "$limit" sh -c 'exit 255'
[ ! -e unfinished.txt ] || fail "limit.sh, program that ran: the file for a reason stays"

# bash gets a signal when a child ends, so each place where it blocks or allows signals is held up
# once, long enough for the program to end there
cat >delay.rs <<'EOF' || exit 2
use std::sync::atomic::{AtomicU32, Ordering};
use std::{env, process, sync::OnceLock, thread, time::Duration};

static SHELL: OnceLock<(u32, Option<u32>)> = OnceLock::new();
static CALLS: AtomicU32 = AtomicU32::new(0);

unsafe extern "C" {
    fn pthread_sigmask(how: i32, set: *const u8, old: *mut u8) -> i32;
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sigprocmask(how: i32, set: *const u8, old: *mut u8) -> i32 {
    let delayed = || env::var("DELAYED").ok()?.parse().ok();
    let (shell, delayed) = SHELL.get_or_init(|| (process::id(), delayed()));
    let status = unsafe { pthread_sigmask(how, set, old) };
    let call = CALLS.fetch_add(1, Ordering::Relaxed);
    if process::id() == *shell && Some(call) == *delayed {
        thread::sleep(Duration::from_millis(30));
    }
    status
}
EOF
rustc --edition 2024 --crate-type cdylib -o delay.so delay.rs || exit 2
for delayed in {0..149}; do
	DELAYED=$delayed LD_PRELOAD="$work/delay.so" limited_ends "delay at $delayed" 7 "" "" "$limit" sh -c 'exit 7'
done
[ -z "$(ls -A temporary)" ] || fail "limit.sh: temporary files stay: $(ls -A temporary)"

"$limit" sh -c 'echo $$ >program.txt; exec sleep 60' &
running=$!
until [ -s program.txt ]; do sleep 0.01; done
kill -KILL "$running"
wait "$running" 2>/dev/null
for ((turn = 0; turn < 500; turn++)); do
	kill -0 "$(<program.txt)" 2>/dev/null || break
	sleep 0.01
done
[ "$turn" -lt 500 ] || fail "limit.sh, killed: the program goes on"

exit $result
