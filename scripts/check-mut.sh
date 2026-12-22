#!/bin/bash
set -u

root=$(git rev-parse --show-toplevel) || exit 2
cd "$root" || exit 2
work=$(mktemp -d) || exit 2
trap 'rm -rf "$work"' EXIT
scripts/ast-grep.sh scan --rule sg/count/mutable-bindings.yml --json=compact src >"$work/mut.json" || exit 2
scripts/ast-grep.sh scan --rule sg/count/functions.yml --json=compact src >"$work/fn.json" || exit 2
python3 -I - "$work/mut.json" "$work/fn.json" <<'PY'
import collections
import json
import re
import sys


def misbehaved(kind, value, trace):
    sys.stderr.write("%s: %s: %s\n" % (sys.argv[0], kind.__name__, value))
    sys.exit(2)


sys.excepthook = misbehaved

mutables = json.load(open(sys.argv[1]))
functions = json.load(open(sys.argv[2]))
limit = 2


def start(match):
    return (match["range"]["start"]["line"], match["range"]["start"]["column"])


def end(match):
    return (match["range"]["end"]["line"], match["range"]["end"]["column"])


names = {}
occurrences = collections.Counter()
for function in sorted(functions, key=lambda f: (f["file"], start(f))):
    found = re.search(r"\bfn\s+([A-Za-z_][A-Za-z0-9_]*)", function["text"])
    name = found.group(1) if found else "?"
    occurrences[(function["file"], name)] += 1
    suffix = "" if occurrences[(function["file"], name)] == 1 else "#%d" % occurrences[(function["file"], name)]
    names[(function["file"], start(function))] = name + suffix

counts = collections.Counter()
for mutable in mutables:
    enclosing = [
        f for f in functions
        if f["file"] == mutable["file"] and start(f) <= start(mutable) <= end(f)
    ]
    if not enclosing:
        counts[(mutable["file"], "<top level>")] += 1
        continue
    innermost = max(enclosing, key=start)
    counts[(innermost["file"], names[(innermost["file"], start(innermost))])] += 1

violations = [
    "%s: %s has %d mutable bindings, %d allowed" % (path, name, count, limit)
    for (path, name), count in sorted(counts.items())
    if count > limit
]
total = sum(counts.values())
print("mutable bindings in production code: %d" % total)
for violation in violations:
    print(violation)
sys.exit(1 if violations else 0)
PY
