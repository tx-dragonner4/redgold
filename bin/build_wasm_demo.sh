#!/bin/bash
set -e

echo "Checking Rust toolchain..."
rustup show

# Add wasm target if not already added
echo "Adding wasm32-unknown-unknown target..."
rustup target add wasm32-unknown-unknown

# Verify the target was added correctly
echo "Verifying wasm target installation..."
if ! rustup target list --installed | grep -q "wasm32-unknown-unknown"; then
    echo "Error: Failed to install wasm32-unknown-unknown target"
    exit 1
fi

# Install wasm-bindgen-cli if not already installed
if ! command -v wasm-bindgen &> /dev/null; then
    echo "Installing wasm-bindgen-cli..."
    cargo install wasm-bindgen-cli
fi

# Verify wasm-bindgen-cli installation
echo "Verifying wasm-bindgen-cli installation..."
if ! command -v wasm-bindgen &> /dev/null; then
    echo "Error: Failed to install wasm-bindgen-cli"
    exit 1
fi

# Build the wasm package
echo "Building WASM package..."
unset RUSTFLAGS;
cargo build -p redgold-gui --target wasm32-unknown-unknown

# Check if the build was successful
if [ $? -ne 0 ]; then
    echo "Error: Failed to build WASM package"
    exit 1
fi

# Create demo directory if it doesn't exist
DEMO_DIR="wasm_demo"
mkdir -p $DEMO_DIR

# Generate JavaScript bindings for wasm
echo "Generating JS bindings..."
wasm-bindgen --target web --out-dir $DEMO_DIR target/wasm32-unknown-unknown/debug/redgold_gui.wasm

# Copy the demo HTML to the output directory
echo "Copying demo HTML..."
cp crates/gui/wasm_demo.html $DEMO_DIR/index.html

echo "============================================"
echo "Build complete! To run the demo:"
echo "1. cd crates/gui/$DEMO_DIR"
echo "2. python3 -m http.server 8080"
echo "3. Open http://localhost:8080 in your web browser"
echo "============================================"
echo "Running that now"

cd $DEMO_DIR
python3 -m http.server 8080
