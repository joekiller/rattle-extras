#!/bin/bash
# Builds the crates that are in the Rust dialect, and runs their unit and doc tests with stable rustc, without Cargo or any
# crate from outside. This says nothing about Rattle, nor about contracts, which Rust can't read.
set -euo pipefail
source=$(cd "$(dirname "$0")" && pwd)
cd "$(mktemp -d)"

# rust CRATE: prints the crate's root as stable Rust reads it. A crate with contracts is copied without them first: each
# clause is a line of its own, so this drops those lines, but keeps the `;` that ends a trait's method. Then it gives `.rt` files the
# name that Rust looks for.
rust() {
  if ! compgen -G "$source/$1/src/*.rt" > /dev/null; then echo "$source/$1/src/lib.rs"; return; fi
  mkdir -p "without_contracts/$1"
  cp -r "$source/$1/src" "without_contracts/$1/"
  local file
  for file in "without_contracts/$1"/src/*.rt; do
    sed -E -e 's/^ *(requires|ensures|panics_only_if)( [a-z_]+)? \{.*\};$/;/' -e '/^ *((requires|ensures|panics_only_if|ghost)( [a-z_]+)?( =|:)? \{.*\}[;,]?|#!?\[(total|dialect\(Rust\))\]|use std::lang::rust::native::.*;)$/d' \
      "$file" > "${file%.rt}.rs"
    rm "$file"
  done
  echo "without_contracts/$1/src/lib.rs"
}

# check CRATE [DEPENDENCY..]
check() {
  local crate=$1 root dependency externs=()
  root=$(rust "$1")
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
check keyvalues
check tf2_schema keyvalues
