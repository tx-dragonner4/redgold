# Redgold WASM Integration

This guide explains how to use Redgold WebAssembly (WASM) exports in JavaScript applications.

## Overview

The Redgold GUI crate includes functions that can be exported to WebAssembly and used in web applications. This allows you to call Rust functions directly from JavaScript.

## Building the WASM Module

You can build the WASM module using the provided script:

```bash
# From the project root
./bin/build_wasm_demo.sh
```

This script:
1. Adds the wasm32-unknown-unknown target if not already added
2. Installs wasm-bindgen-cli if not already installed
3. Builds the WASM package
4. Generates JavaScript bindings for the WASM module
5. Creates a demo directory with the necessary files

## Running the Demo

After building, you can run the demo by:

```bash
cd wasm_demo
python -m http.server 8080
```

Then open your browser to http://localhost:8080

## Integrating WASM Functions in Your JavaScript

To use Redgold WASM functions in your JavaScript code:

1. Import the generated JavaScript bindings:

```javascript
import init, { add } from './path/to/redgold_gui.js';

async function runApp() {
  // Initialize the WASM module
  await init();
  
  // Now you can call the exported functions
  const result = add(5n, 7n);
  console.log(`The sum is: ${result}`);
}

runApp();
```

Note: For functions accepting or returning 64-bit integers (u64/i64), you must use BigInt in JavaScript (values with 'n' suffix).

## Available WASM Functions

Currently, the following functions are exported to WASM:

- `add(left: u64, right: u64) -> u64`: Adds two u64 numbers and returns their sum

## Adding More WASM Exports

To export more functions to WASM, annotate them with `#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]` in the Rust code:

```rust
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub fn my_function(param1: i32, param2: String) -> String {
    // Function implementation
}
```

Then rebuild the WASM module to make the new functions available to JavaScript.

## Troubleshooting

If you encounter issues:

1. Make sure you're using the correct types when calling WASM functions
2. For u64/i64 values, use BigInt in JavaScript
3. Check the browser console for error messages
4. Ensure you're awaiting the initialization of the WASM module before calling any functions

## Resources

- [wasm-bindgen documentation](https://rustwasm.github.io/docs/wasm-bindgen/)
- [WebAssembly MDN docs](https://developer.mozilla.org/en-US/docs/WebAssembly) 