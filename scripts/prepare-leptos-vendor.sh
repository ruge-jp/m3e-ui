#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
DEST_DIR="${1:-vendor}"
CARGO_CACHE_ROOT="${CARGO_HOME:-$HOME/.cargo}/registry/cache"
mkdir -p "$DEST_DIR"

tmp_dir="$(mktemp -d)"
trap 'rm -rf "$tmp_dir"' EXIT

cat > "${tmp_dir}/Cargo.toml" <<'EOF'
[package]
name = "leptos-vendor-fetch"
version = "0.0.0"
edition = "2024"

[lib]
path = "lib.rs"

[dependencies]
either_of = "=0.1.9"
leptos = { version = "=0.8.23", default-features = false }
reactive_graph = "=0.2.16"
reactive_stores = "=0.4.4"
tachys = "=0.2.19"
EOF
: > "${tmp_dir}/lib.rs"
cargo fetch --manifest-path "${tmp_dir}/Cargo.toml" --quiet

while read -r digest file; do
  [[ -z "$digest" ]] && continue
  archive="${DEST_DIR}/${file}.crate"
  if [[ ! -f "$archive" ]]; then
    cached="$(find "$CARGO_CACHE_ROOT" -type f -name "${file}.crate" -print -quit)"
    if [[ -z "$cached" ]]; then
      echo "crate archive not found in cargo cache: ${file}.crate" >&2
      exit 1
    fi
    cp "$cached" "$archive"
  fi
  echo "${digest}  ${archive}" | sha256sum -c -
  rm -rf "${DEST_DIR:?}/${file}"
  tar -xzf "$archive" -C "$DEST_DIR"
  sed -i '/^\[dependencies.paste\]$/{n;s/version = "1.0"/package = "pastey"\nversion = "0.2"/;}' "${DEST_DIR}/${file}/Cargo.toml"
done < "${SCRIPT_DIR}/leptos-crates.sha256"
