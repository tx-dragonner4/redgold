#!/bin/bash
set -e

# Add wasm target if not already added
rustup target add wasm32-unknown-unknown

# Install wasm-bindgen-cli if not already installed
# cargo install wasm-bindgen-cli
cargo install -f wasm-bindgen-cli --version 0.2.100

unset RUSTFLAGS
# Build the wasm package
cargo build -p redgold-gui --target wasm32-unknown-unknown --release

rm -rf vue-explorer/src/wasm/*

# Generate JavaScript bindings
# wasm-bindgen --target web --out-dir vue-explorer/src/wasm target/wasm32-unknown-unknown/debug/redgold_gui.wasm
wasm-bindgen --target web --out-dir vue-explorer/src/wasm target/wasm32-unknown-unknown/release/redgold_gui.wasm

# Ensure public/wasm directory exists
mkdir -p vue-explorer/public/wasm

# Copy WASM files to public directory for serving from the web server
cp vue-explorer/src/wasm/* vue-explorer/public/wasm/

echo "WASM files compiled and copied to both src/wasm and public/wasm directories"
