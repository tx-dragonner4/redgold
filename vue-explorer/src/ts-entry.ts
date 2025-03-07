/* eslint-disable */
// This is a minimal TypeScript entry point that can be imported from main.js
// to verify TypeScript is working without modifying existing JavaScript code

import demoTypeScript from './utils/typescript-example';

// Export a function that can be called from JavaScript
export function initTypeScript(): void {
  // console.log('TypeScript entry point initialized');
  demoTypeScript();
}

// Also export the demo function directly
export { demoTypeScript };

// Log a message when this module is imported
// console.log('TypeScript module loaded successfully');
