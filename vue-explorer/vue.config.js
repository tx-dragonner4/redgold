const { defineConfig } = require('@vue/cli-service')
const path = require('path')

module.exports = defineConfig({
  transpileDependencies: true,
  // Disable TypeScript type checking
  parallel: false,
  // Explicitly set the publicPath to ensure favicon works in development
  publicPath: '/',
  chainWebpack: config => {
    config.plugins.delete('fork-ts-checker');
    
    // Clear all entries
    config.entryPoints.clear();
    
    // Add your entry
    config.entry('app')
      .add('./src/main.js')
      .end();
  }
})
