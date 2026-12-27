#!/bin/bash

exec 9>&2

take() {
	local profile=${1#target/}
	(flock -s 8 && cp "$@" "$work/") 8<"target/${profile%%/*}/.cargo-artifact-lock" || exit 2
}

limited() {
	finished "$root/scripts/limit.sh" "$@"
}

finished() {
	local unfinished="$work/unfinished.$BASHPID" status
	echo "limit.sh gives no reason" 2>&9 >"$unfinished" || exit 2
	LIMIT_UNFINISHED=$unfinished "$@"
	status=$?
	[ -e "$unfinished" ] || return "$status"
	# the caller may have sent the errors to a file that nobody sees any more
	[ ! -f /dev/fd/2 ] || [ /dev/fd/2 -ef /dev/fd/9 ] || tail -n 5 /dev/fd/2 >&9
	echo "${0##*/}: limit.sh failed: $(<"$unfinished")" >&9
	exit 2
}
