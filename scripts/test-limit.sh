#!/bin/bash
set -u

root=$(git rev-parse --show-toplevel) || exit 2
command -v rustc >/dev/null || { echo "test-limit: rustc not found" >&2; exit 2; }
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
	local name=$1 status=$2 stdout=$3 stderr=$4 actual
	shift 4
	"$@" >stdout.txt 2>stderr.txt
	actual=$?
	[ "$actual" -eq "$status" ] || fail "$name: exit status $actual, expected $status"
	[ "$(<stdout.txt)" = "$stdout" ] || fail "$name: standard output is \"$(<stdout.txt)\", expected \"$stdout\""
	[ "$(<stderr.txt)" = "$stderr" ] || fail "$name: standard error is \"$(<stderr.txt)\", expected \"$stderr\""
}

limit="$root/scripts/limit.sh"
sed 's/^seconds=120$/seconds=1/' "$limit" >one-second.sh || exit 2
chmod +x one-second.sh || exit 2
mkdir temporary || exit 2
export TMPDIR="$work/temporary"
for status in 0 1 124 125 255; do
	expect "exit $status" "$status" out err "$limit" sh -c "echo out; echo err >&2; exit $status"
done
for signal in 6 9 11 15; do
	expect "signal $signal" $((128 + signal)) out err "$limit" sh -c "echo out; echo err >&2; kill -$signal \$\$"
done
expect "standard input" 0 $'a\nb' "" "$limit" cat <<<$'a\nb'
expect "closed standard input" 0 "" "" "$limit" sh -c '[ ! -e /proc/$$/fd/0 ]' <&-
expect "closed standard error" 7 "" "" sh -c '"$1" sh -c "exit 7" 2>&-' sh "$limit"
expect "own files" 0 "" "" "$limit" sh -c '[ ! -e /proc/$$/fd/3 ] && [ ! -e /proc/$$/fd/4 ]' 3>&- 4>&-
expect "limits" 0 $'0\n2097152\n16384' "" "$limit" bash -c 'ulimit -c; ulimit -d; ulimit -f'
started=$SECONDS
expect "time" 124 out "limit.sh: sh -c echo out; exec sleep 60 reached the limit of 1 seconds" ./one-second.sh sh -c 'echo out; exec sleep 60'
[ $((SECONDS - started)) -lt 30 ] || fail "time: the program is not killed"
expect "child that holds the output" 5 "" "" "$limit" sh -c 'sleep 0.2 & exit 5'
expect "child that outlives the program" 5 "" "" "$limit" sh -c 'sleep 60 5>&- & echo $! >child.txt; exit 5'
kill "$(<child.txt)" || fail "child that outlives the program: limit.sh waits for it"
echo unknown >unfinished.txt || exit 2
LIMIT_UNFINISHED=unfinished.txt expect "missing program" 125 "" "limit.sh: prlimit: failed to execute ./missing: No such file or directory" "$limit" ./missing
[ "$(<unfinished.txt)" = "prlimit: failed to execute ./missing: No such file or directory" ] || fail "missing program: the reason is \"$(<unfinished.txt)\""
LIMIT_UNFINISHED=unfinished.txt "$limit" true >&- 2>stderr.txt
status=$?
[ "$status" -eq 125 ] || fail "closed standard output: exit status $status, expected 125"
[ "$(<unfinished.txt)" = "cannot start true" ] || fail "closed standard output: the reason is \"$(<unfinished.txt)\""
LIMIT_UNFINISHED=unfinished.txt expect "program that ran" 255 "" "" "$limit" sh -c 'exit 255'
[ ! -e unfinished.txt ] || fail "program that ran: the file for a reason stays"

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
	DELAYED=$delayed LD_PRELOAD="$work/delay.so" expect "delay at $delayed" 7 "" "" "$limit" sh -c 'exit 7'
done
[ -z "$(ls -A temporary)" ] || fail "temporary files stay: $(ls -A temporary)"

"$limit" sh -c 'echo $$ >program.txt; exec sleep 60' &
running=$!
until [ -s program.txt ]; do
	kill -0 "$running" || { fail "killed: the program does not start"; exit "$result"; }
	sleep 0.01
done
kill -KILL "$running"
wait "$running" 2>/dev/null
for ((turn = 0; turn < 500; turn++)); do
	kill -0 "$(<program.txt)" 2>/dev/null || break
	sleep 0.01
done
[ "$turn" -lt 500 ] || fail "killed: the program goes on"

exit $result
