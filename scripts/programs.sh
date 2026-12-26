#!/bin/bash

take() {
	(flock -s 8 && cp "$@" "$work/") 8<target/debug/.cargo-artifact-lock || exit 2
}
