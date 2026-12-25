#!/bin/bash
set -uo pipefail

limit_mib=5120
[ $# -eq 0 ] || { echo "usage: check-storage.sh" >&2; exit 2; }
root=$(git rev-parse --show-toplevel) || exit 2
places=()
for place in "$root/target" "$root/out" "${TMPDIR:-/tmp}" "${XDG_CACHE_HOME:-$HOME/.cache}"; do
	[ ! -d "$place" ] || places+=("$place")
done
# du fails for a file that another program removes while it counts, but still prints the sum
sizes=$(du --total --block-size=1M --max-depth=2 "${places[@]}" 2>/dev/null | sort -rn)
used=$(awk -F'\t' '$2 == "total" {print $1}' <<<"$sizes")
[ -n "$used" ] || { echo "check-storage.sh: du counted nothing" >&2; exit 2; }
[ "$used" -gt "$limit_mib" ] || exit 0
echo "FAIL the work takes $used MiB of storage, more than $limit_mib MiB: remove what is not needed any more"
echo "the largest folders in MiB:"
grep -v $'\ttotal$' <<<"$sizes" | sed -n 1,12p
exit 1
