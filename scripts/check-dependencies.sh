#!/bin/bash
set -uo pipefail

root=$(git rev-parse --show-toplevel) || exit 2
cd "$root" || exit 2
command -v jq >/dev/null || { echo "check-dependencies: jq not found" >&2; exit 2; }
metadata=$(cargo metadata --quiet --format-version 1 --no-deps --offline 2>/dev/null || cargo metadata --quiet --format-version 1 --no-deps) || exit 2
allowed=$(awk '!/^[[:space:]]*(#|$)/ {print $1 " " $2}' scripts/allowed-crates.txt) || exit 2
dependencies=$(jq -r '.packages[] | .dependencies[] | "\(.kind // "normal") \(.name)"' <<<"$metadata" | sort -u) || exit 2

violations=''
while read -r kind name; do
	[ -n "$kind" ] || continue
	grep -qxF "$kind $name" <<<"$allowed"
	case $? in
	0) ;;
	1) violations="$violations- $kind dependency \`$name\` is not in scripts/allowed-crates.txt"$'\n' ;;
	*) exit 2 ;;
	esac
done <<<"$dependencies"
if [ -n "$violations" ]; then
	echo "dependencies not allowed (adding one goes through human review):" >&2
	printf '%s' "$violations" >&2
	exit 1
fi
