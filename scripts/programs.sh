#!/bin/bash

exec 9>&2

take() {
	(flock -s 8 && cp "$@" "$work/") 8<target/debug/.cargo-artifact-lock || exit 2
}

limited() {
	"$root/scripts/limit.sh" "$@"
	local status=$?
	[ "$status" -ne 125 ] || { echo "$1 cannot be started" >&9; exit 2; }
	return "$status"
}
