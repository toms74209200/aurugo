#!/bin/bash
set -u

seconds=120
memory_mib=2048
file_mib=16
[ $# -ge 1 ] || { echo "usage: limit.sh <command> [args...]" >&2; exit 2; }
errors=$(mktemp) || exit 125
trap 'rm -f "$errors"' EXIT
exec 3>&1
exec 4< <(exec 5>&1 >&3 3>&- && exec setpriv --pdeathsig KILL \
	prlimit --core=1 --data=$((memory_mib << 20)) --fsize=$((file_mib << 20)) "$@" 2>"$errors")
program=$!
read -r -t "$seconds" -u 4
ended=$?
[ "$ended" -le 128 ] || kill -KILL "$program"
wait "$program"
status=$?
full=$(find -L "/proc/$$/fd/1" "$errors" -size +$(((file_mib << 20) - 1))c) || exit 2
reached=''
if [ "$ended" -gt 128 ]; then
	reached="$seconds seconds"
elif [ "$status" -eq 153 ] || [ -n "$full" ]; then
	reached="$file_mib MiB in a file"
elif [ "$status" -ne 0 ] && grep -qE '^(memory allocation of [0-9]+ bytes failed|fatal error: .*(out of memory|cannot allocate memory))' "$errors"; then
	reached="$memory_mib MiB of memory"
fi
[ -z "$reached" ] || echo "limit.sh: $* reached the limit of $reached" >&2
[ ! -s "$errors" ] || cat "$errors" >&2 || exit 2
[ -z "$reached" ] || exit 124
if [ "$status" -eq 126 ] || [ "$status" -eq 127 ]; then
	! grep -q '^prlimit: failed to execute ' "$errors" || exit 125
fi
exit "$status"
