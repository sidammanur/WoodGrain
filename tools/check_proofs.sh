#!/bin/sh
# Builds the proofs, then fails on any shortcut or any axiom beyond Lean's three.
set -eu
cd "$(dirname "$0")/../lean"
if grep -rnwE 'sorry|admit|native_decide|axiom|unsafe|implemented_by|extern' \
    Main.lean WoodGrain.lean WoodGrain; then
  echo "a proof shortcut was found" >&2
  exit 1
fi
lake build --quiet
out=$(lake env lean Axioms.lean)
echo "$out"
[ "$(echo "$out" | grep -c 'depends on axioms: \[propext, Classical.choice, Quot.sound\]$')" = 4 ] || {
  echo "the axioms are not the expected ones" >&2
  exit 1
}
