const { defineConfig } = require('@vue/cli-service')
const path = require('path')

module.exports = defineConfig({
  transpileDependencies: true,
  // Disable TypeScript type checking
  parallel: false,
  // Explicitly set the publicPath to ensure favicon works in development
  publicPath: process.env.NODE_ENV === 'production' ? '/' : '/',
  // Configure dev server to watch the wasm directory
  devServer: {
    watchFiles: {
      paths: ['src/wasm/**/*'],
      options: {
        usePolling: true,
      },
    },
  },
  chainWebpack: config => {
    config.plugins.delete('fork-ts-checker');
    
    // Clear all entries
    config.entryPoints.clear();
    
    // Add your entry
    config.entry('app')
      .add('./src/main.js')
      .end();
      
    // Ensure favicon is properly copied to the output directory
    config.plugin('copy').tap(args => {
      args[0].patterns.push({
        from: path.resolve(__dirname, 'public/favicon.ico'),
        to: path.resolve(__dirname, 'dist')
      });
      return args;
    });
  }
})
