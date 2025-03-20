// WASM loader utility that handles dynamic loading and reloading of WASM modules

// Keep track of the current WASM module
let currentWasmModule = null;
let wasmLoadListeners = [];

// Function to load the WASM module
export async function loadWasmModule() {
  try {
    // Import the WASM initialization function
    // Try to load from multiple possible locations
    const possiblePaths = [
      // First try the public directory (where it should be for production)
      new URL('/wasm/redgold_gui.js', window.location.origin).href,
      // Then try relative to the current path
      './wasm/redgold_gui.js',
      // Then try from src directory (for development)
      '../wasm/redgold_gui.js',
      // Then try the absolute path from src
      '/src/wasm/redgold_gui.js'
    ];
    
    let error;
    // Try each path until one succeeds
    for (const path of possiblePaths) {
      try {
        console.log('Trying to load WASM from:', path);
        // Use dynamic import with path (needed for proper path resolution)
        const importPath = path.startsWith('http') ? 
          /* @vite-ignore */ path : 
          /* @vite-ignore */ path;
        
        const initWasm = await import(importPath).then(module => module.default);
        
        // Initialize the WASM module
        const wasmModule = await initWasm();
        
        // Store the current module
        currentWasmModule = wasmModule;
        
        // Notify listeners that the WASM module has been loaded/reloaded
        notifyListeners(wasmModule);
        
        console.log('WASM module loaded successfully from:', path);
        return wasmModule;
      } catch (e) {
        console.warn(`Failed to load WASM from ${path}:`, e);
        error = e;
        // Continue to the next path
      }
    }
    
    // If we get here, all paths failed
    console.error('Failed to load WASM module from all possible paths');
    throw error;
  } catch (error) {
    console.error('Failed to load WASM module:', error);
    throw error;
  }
}

// Function to get the current WASM module or load it if not loaded
export async function getWasmModule() {
  if (!currentWasmModule) {
    return loadWasmModule();
  }
  return currentWasmModule;
}

// Function to register a listener for WASM module load/reload events
export function addWasmLoadListener(listener) {
  wasmLoadListeners.push(listener);
  
  // If we already have a module loaded, notify the listener immediately
  if (currentWasmModule) {
    listener(currentWasmModule);
  }
  
  // Return a function to remove the listener
  return () => {
    wasmLoadListeners = wasmLoadListeners.filter(l => l !== listener);
  };
}

// Function to notify all listeners of a WASM module load/reload
function notifyListeners(wasmModule) {
  wasmLoadListeners.forEach(listener => {
    try {
      listener(wasmModule);
    } catch (error) {
      console.error('Error in WASM load listener:', error);
    }
  });
}

// Setup a WebSocket connection to listen for WASM recompile events
export function setupWasmReloadListener() {
  // Check if we're in a browser environment
  if (typeof window === 'undefined') return;
  
  // Create a MutationObserver to watch for changes to the WASM script tag
  const observer = new MutationObserver((mutations) => {
    for (const mutation of mutations) {
      if (mutation.type === 'childList') {
        // If a script tag was added and it's the WASM module, reload it
        const addedNodes = Array.from(mutation.addedNodes);
        const wasmScriptAdded = addedNodes.some(node => 
          node.tagName === 'SCRIPT' && 
          node.src && 
          node.src.includes('redgold_gui.js')
        );
        
        if (wasmScriptAdded) {
          console.log('WASM script changed, reloading module...');
          loadWasmModule().catch(err => {
            console.error('Failed to reload WASM module:', err);
          });
          break;
        }
      }
    }
  });
  
  // Start observing the document head for script changes
  observer.observe(document.head, { childList: true, subtree: true });
  
  // Also set up a polling mechanism as a fallback
  setInterval(() => {
    // Check if the WASM file has been modified
    // Use absolute path from base URL to avoid path resolution issues
    const wasmUrl = new URL('/wasm/redgold_gui.js', window.location.origin).href;
    
    fetch(wasmUrl, { method: 'HEAD', cache: 'no-store' })
      .then(response => {
        if (response.ok) {
          const lastModified = response.headers.get('Last-Modified');
          if (lastModified && window.lastWasmModified !== lastModified) {
            window.lastWasmModified = lastModified;
            console.log('WASM file modified, reloading module...');
            loadWasmModule().catch(err => {
              console.error('Failed to reload WASM module:', err);
            });
          }
        } else {
          console.warn(`WASM file check returned status: ${response.status}`);
        }
      })
      .catch(err => {
        console.error('Error checking WASM file modification:', err);
      });
  }, 2000); // Check every 2 seconds
  
  return observer;
}
