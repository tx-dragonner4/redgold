#!/usr/bin/env node

const { spawn, execSync } = require('child_process');
const chokidar = require('chokidar');
const path = require('path');
const fs = require('fs');

// Paths to watch for changes
const watchPaths = [
  path.resolve(__dirname, '../crates/gui/src/**/*.rs'),
  path.resolve(__dirname, '../crates/gui/Cargo.toml')
];

// Ensure the wasm directory exists
const wasmDir = path.resolve(__dirname, 'src/wasm');
if (!fs.existsSync(wasmDir)) {
  fs.mkdirSync(wasmDir, { recursive: true });
}

// Function to compile WASM
function compileWasm() {
  console.log('🔄 Changes detected in Rust files, recompiling WASM...');
  try {
    // Run the wasm_gui_compile.sh script
    execSync(path.resolve(__dirname, '../bin/wasm_gui_compile.sh'), {
      stdio: 'inherit'
    });
    console.log('✅ WASM compilation successful!');
  } catch (error) {
    console.error('❌ WASM compilation failed:', error.message);
  }
}

// Initial compilation
console.log('🚀 Initial WASM compilation...');
compileWasm();

// Watch for changes
console.log('👀 Watching for changes in Rust files...');
const watcher = chokidar.watch(watchPaths, {
  persistent: true,
  ignoreInitial: true
});

watcher.on('change', (path) => {
  console.log(`File changed: ${path}`);
  compileWasm();
});

watcher.on('error', (error) => {
  console.error(`Watcher error: ${error}`);
});

// Keep the process running
process.stdin.resume();

// Handle process termination
process.on('SIGINT', () => {
  console.log('Stopping WASM watcher...');
  watcher.close().then(() => process.exit(0));
});
