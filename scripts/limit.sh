#!/bin/bash
set -uo pipefail
# the last part of a pipeline runs in this shell, so what it sets is known after it
shopt -s lastpipe

seconds=120
memory_mib=2048
file_mib=16
# a program can end with every status, so a caller that has to know whether limit.sh failed
# names a file: it is gone when the program ran, and else it stays and holds the reason
unfinished=${LIMIT_UNFINISHED:-}
unset LIMIT_UNFINISHED
fail() {
	echo "limit.sh: $*" >&2
	[ -z "$unfinished" ] || echo "$*" >"$unfinished"
	exit 125
}

[ $# -ge 1 ] || fail "usage: limit.sh <command> [args...]"
errors=$(mktemp 2>&1) || fail "$errors"
done_with=("$errors")
trap 'rm -f "${done_with[@]}"' EXIT
# without room for the errors, the reason of a failure to start would be lost
echo 2>/dev/null >"$errors" || fail "$(echo 2>&1 >"$errors")"
exec 3>&1
# the status comes from a pipeline, as bash can lose that of a process substitution: a child that
# ends before bash has noted it is never found again, and `wait` then gives 255
(exec 5>&1 >&3 3>&- 2>"$errors" && echo "$BASHPID" >&5 && exec setpriv --pdeathsig KILL \
	prlimit --core=1 --data=$((memory_mib << 20)) --fsize=$((file_mib << 20)) "$@") | {
	# bash would report there a program that a signal ends
	exec 4>&2 2>/dev/null
	read -r program
	read -r -t "$seconds"
	ended=$?
	[ "$ended" -le 128 ] || kill -KILL "$program"
}
status=$?
exec 2>&4 4>&-
[ -n "$program" ] || fail "cannot start $1"
if [ "$status" -ne 0 ] && read -r first <"$errors"; then
	case $first in
	"$0: "* | "setpriv: "* | "prlimit: "*) fail "$first" ;;
	esac
fi
full=$(find -L "/proc/$$/fd/1" "$errors" -size +$(((file_mib << 20) - 1))c 2>&1) || fail "cannot measure the output of $1: $full"
reached=''
if [ "$ended" -gt 128 ]; then
	reached="$seconds seconds"
elif [ "$status" -eq 153 ] || [ -n "$full" ]; then
	reached="$file_mib MiB in a file"
elif [ "$status" -ne 0 ]; then
	grep -qE '^(memory allocation of [0-9]+ bytes failed|fatal error: .*(out of memory|cannot allocate memory))' "$errors"
	case $? in
	0) reached="$memory_mib MiB of memory" ;;
	1) ;;
	*) fail "cannot search the errors of $1" ;;
	esac
fi
[ -z "$reached" ] || echo "limit.sh: $* reached the limit of $reached" >&2
[ ! -s "$errors" ] || cat "$errors" >&2 || fail "cannot show the errors of $1"
[ -z "$unfinished" ] || done_with+=("$unfinished")
[ -z "$reached" ] || exit 124
exit "$status"
