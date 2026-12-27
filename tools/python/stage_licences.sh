#!/usr/bin/env bash
# Copies the licence files of the repository root into python/ before maturin builds a wheel.
# Run from the repository root. Stops when one of the root files is missing.
# A python/ entry that is already a symbolic link to the root file (git keeps python/LICENSE-*
# as links) is left as it is.
set -euo pipefail

for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ ! -f "$name" ]; then
    echo "stage_licences: ERROR: $name is missing in the repository root" >&2
    exit 1
  fi
  target="python/$name"
  if [ -L "$target" ] && [ "$(readlink -f "$target")" = "$(readlink -f "$name")" ]; then
    continue
  fi
  ln -sfn "../$name" "$target"
done
echo "stage_licences: LICENSE-MIT, LICENSE-APACHE and NOTICE are in python/"
