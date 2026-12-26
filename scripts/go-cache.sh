#!/bin/bash
set -u

[ $# -eq 1 ] || { echo "usage: go-cache.sh <dir>" >&2; exit 2; }
root=$(git rev-parse --show-toplevel) || exit 2
library="$root/out/go-build"
GOCACHE="$library" go build cmp fmt maps math regexp slices strconv strings unicode unicode/utf16 || exit 2
cp -r "$library" "$1" || exit 2
