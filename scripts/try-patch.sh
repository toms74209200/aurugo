#!/bin/bash
set -u

# runs a command on a commit with the patch from the standard input, such as a fault that the
# tests have to notice:
#
#   scripts/try-patch.sh HEAD cargo test --quiet --lib <<'EOF'
#   --- a/src/primitive.rs
#   +++ b/src/primitive.rs
#   @@ -24 +24 @@
#   -            Integer::I8 | Integer::U8 => 8,
#   +            Integer::I8 | Integer::U8 => 9,
#   EOF
#
# The line numbers may be off: the nearest lines that match are taken, and it shows which.
#
# The patched copy lies in memory, at the path of the repository, and only the command and its
# children see it there. So an absolute path leads to the copy too, no build meets the target/ of
# the working tree, and the kernel removes everything with the last process, however that ends.
#
# It exits with the status of the command, or with 2 and a reason when it could not run it.
# A build that fills the copy fails as well, and the linker does not say why: no single check of
# the project needs as much, but all of them in one run nearly do.
memory_mib=2048
fail() {
	echo "try-patch.sh: $*" >&2
	exit 2
}

inside() {
	local root=$1 commit=$2 host
	shift 2
	cd "$root" || exit 2
	mount -t tmpfs -o "size=${memory_mib}m" tmpfs target || fail "cannot get memory for the copy"
	mkdir -p target/out/tools target/out/tmp || exit 2
	mount -o bind,ro out/tools target/out/tools || fail "cannot share out/tools"
	git archive "$commit" | tar -x -C target || fail "cannot copy $commit"
	mount --rbind target "$root" || fail "cannot put the copy at $root"
	cd "$root" || exit 2
	# the scripts ask git for the root
	git init --quiet || exit 2
	git apply --verbose --recount --unidiff-zero >&2 || fail "the patch does not apply to $commit"
	command -v "$1" >/dev/null || fail "$1 not found"
	host=$(rustc --print host-tuple) || exit 2
	host=${host^^}
	export "CARGO_TARGET_${host//-/_}_RUNNER=$root/scripts/limit.sh"
	export TMPDIR="$root/out/tmp"
	setpriv --ambient-caps=-all --inh-caps=-all "$@" </dev/null
}

[ $# -ge 2 ] || { echo "usage: try-patch.sh <commit> <command> [args...] <patch" >&2; exit 2; }
root=$(git rev-parse --show-toplevel) || exit 2
commit=$(git rev-parse --verify --quiet "$1^{commit}") || fail "$1 is no commit"
shift
mkdir -p "$root/target" "$root/out/tools" || exit 2
apart=(unshare --user --map-current-user --keep-caps --mount --pid --mount-proc --fork --kill-child)
"${apart[@]}" true || fail "cannot hide the copy from other programs"
export memory_mib
export -f fail inside
setpriv --pdeathsig KILL "${apart[@]}" \
	bash -uo pipefail -c 'inside "$@"' try-patch.sh "$root" "$commit" "$@" <&0 &
copy=$!
trap 'kill -KILL "$copy"; exit 2' INT TERM
wait "$copy"
