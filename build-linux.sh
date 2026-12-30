#!/usr/bin/env bash
set -e
cargo build --release
install -m755 target/release/neo ~/.local/bin/neo
echo "Terpasang: ~/.local/bin/neo"
