#!/bin/bash
set -u

root=$(git rev-parse --show-toplevel) || exit 2
cd "$root" || exit 2
command -v cargo >/dev/null || { echo "lint: cargo not found" >&2; exit 2; }

mkdir -p out/exceptions || exit 2
grep -rnE '^\s*#!?\[expect\(' --include='*.rs' src >out/exceptions/lint.txt
[ $? -le 1 ] || exit 2

result=0
cargo fmt --all --check || result=1
cargo clippy --quiet --all-targets -- -D warnings || result=1
exit $result
