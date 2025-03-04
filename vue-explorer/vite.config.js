// vite.config.js
import {defineConfig} from 'vite'
import vue from '@vitejs/plugin-vue'
import wasm from "vite-plugin-wasm"
import topLevelAwait from "vite-plugin-top-level-await"
import { resolve } from 'path'

export default defineConfig({
    plugins: [vue(), wasm(), topLevelAwait()],
    server: {
        proxy: {
            '/api': 'http://localhost:16481'
        },
        watch: {
            // Watch the wasm directory for changes
            include: ['src/wasm/**/*'],
            // Use polling for more reliable file watching
            usePolling: true,
            // Decrease polling interval for better performance
            interval: 1000,
        }
    },
    optimizeDeps: {
        exclude: ['redgold_gui.wasm']
    },
    build: {
        target: 'esnext',
    },
    resolve: {
        alias: {
            '@': '/src'
        }
    },
    // Ensure favicon is properly served in development
    publicDir: 'public'
})
