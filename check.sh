#!/bin/bash
# Builds the crates that are in the Rust dialect, and runs their unit and doc tests with stable rustc, without Cargo or any
# crate from outside. This says nothing about Rattle.
set -euo pipefail
source=$(cd "$(dirname "$0")" && pwd)
cd "$(mktemp -d)"

# check CRATE [DEPENDENCY..]
check() {
  local crate=$1 root=$source/$1/src/lib.rs dependency externs=()
  shift
  for dependency; do externs+=(--extern "$dependency"); done
  echo "== $crate"
  rustc --edition 2024 -L . --crate-type rlib --crate-name "$crate" "$root" "${externs[@]}"
  rustc --edition 2024 -L . -C debug-assertions --test --crate-name "$crate" "$root" "${externs[@]}" -o "$crate.tests"
  "./$crate.tests" --quiet | grep '^test result'
  rustdoc --edition 2024 -L . --test --crate-name "$crate" "$root" "${externs[@]}" --extern "$crate" | grep '^test result'
}

check op_ex
check repr_enum
check digest
