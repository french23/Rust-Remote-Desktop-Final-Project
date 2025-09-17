#!/bin/bash
set -e

echo "Checking Rust version..."
rustc --version
cargo --version

if command -v rustup >/dev/null 2>&1; then
    echo "Updating Rust via rustup..."
    rustup install stable
    rustup default stable
    rustc --version
else
    echo "rustup not installed – skipping update"
fi
