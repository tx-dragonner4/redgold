const { defineConfig } = require('@vue/cli-service')
const path = require('path')
const webpack = require('webpack')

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
  // Configure webpack to handle WebAssembly modules
  configureWebpack: {
    experiments: {
      asyncWebAssembly: true,
    },
    // Define feature flags for Vue 3
    plugins: [
      new webpack.DefinePlugin({
        __VUE_PROD_HYDRATION_MISMATCH_DETAILS__: 'false',
        __VUE_OPTIONS_API__: 'true',
        __VUE_PROD_DEVTOOLS__: 'false'
      })
    ]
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
    
    // Add Buffer polyfill for bitcoinjs-lib
    config.plugin('provide').use(webpack.ProvidePlugin, [{
      Buffer: ['buffer', 'Buffer'],
    }]);
    
    // Add fallbacks for node modules
    config.resolve.fallback = {
      buffer: require.resolve('buffer/'),
    };
  }
})
