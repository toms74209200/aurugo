#!/bin/bash
set -u

root=$(git rev-parse --show-toplevel) || exit 2
for tool in go rustc rustfmt; do
	command -v "$tool" >/dev/null || { echo "characters: $tool not found" >&2; exit 2; }
done
work=$(mktemp -d) || exit 2
trap 'rm -rf "$work"' EXIT
cp -r "$(go env GOROOT)/src/vendor/golang.org/x/text" "$work/text" || exit 2
cp -r "$root/scripts/characters" "$work/text/" || exit 2
printf 'module golang.org/x/text\n\ngo 1.27\n' >"$work/text/go.mod" || exit 2
export GOCACHE="${GOCACHE:-$work/go-build}"
go build -C "$work/text" -o "$work/characters" ./characters || exit 2
"$root/scripts/limit.sh" "$work/characters" >"$work/characters.rs" || exit 2
for tables in escaped classes; do
	(cd "$root" && rustc --edition 2024 -o "$work/$tables" "scripts/characters/$tables.rs") || exit 2
	"$root/scripts/limit.sh" "$work/$tables" >>"$work/characters.rs" || exit 2
done
rustfmt --edition 2024 "$work/characters.rs" || exit 2
cat "$work/characters.rs"
