import "bootstrap/dist/css/bootstrap.min.css"
import "bootstrap"
import "@/assets/global.css"

import {createApp} from 'vue'
import {createRouter, createWebHistory} from 'vue-router'
import App from './App.vue'
// import HelloWorld from './components/HelloWorld.vue'
// import HelloWorld2 from './components/HelloWorld2.vue'
import Dashboard from './components/DashboardScreen.vue'
// import Header from './components/Header.vue'
import HashDetails from "./components/HashDetails.vue";
import { store } from './store';
import FaucetRequest from "@/components/FaucetRequest.vue";
import PoolParties from "@/components/PoolParties.vue"; // Assuming store.js is in the root directory alongside main.js
import AppLayout from './layouts/AppLayout.vue';
import AppScreen from './components/AppScreen.vue';
import PortfolioDetails from './components/PortfolioDetails.vue';
import WalletConnectScreen from './components/WalletConnectScreen.vue';

// Import wallet connection utilities
import './utils/wallet-connect';

// Define routes
const routes = [
    { path: '/hash/:param', component: HashDetails },
    { path: '/', component: Dashboard},
    { path: '/faucet', component: FaucetRequest},
    { path: '/parties', component: PoolParties},
    { 
        path: '/app', 
        component: AppLayout,
        children: [
            { 
                path: '', 
                component: AppScreen,
                beforeEnter: async (to, from, next) => {
                    // Wait for wallet initialization to complete
                    // This ensures localStorage state is properly loaded
                    await new Promise(resolve => {
                        const checkInitialized = () => {
                            if (store.getters.isWalletInitialized) {
                                resolve();
                            } else {
                                setTimeout(checkInitialized, 50);
                            }
                        };
                        checkInitialized();
                    });
                    
                    // Check if wallet is connected or skipped
                    if (store.getters.isWalletConnected || store.getters.isWalletSkipped) {
                        // If wallet is connected or user skipped connection, proceed to app
                        next();
                    } else {
                        // Otherwise redirect to connect screen
                        next('/app/connect');
                    }
                }
            },
            { path: 'connect', component: WalletConnectScreen },
            { path: 'portfolio/:id', component: PortfolioDetails },
            // Add more app-specific routes here as needed
        ]
    }
]

// Create router
const router = createRouter({
    history: createWebHistory(),
    routes
})

// Create app
const app = createApp(App)

// Initialize WASM and Web3Modal before mounting the app
const initializeApp = async () => {
    try {
        // Commented out WASM initialization for now
        // Will be uncommented when WASM module is ready
        /*
        const { initWasm } = await import('./wasm/test');
        const { testConstant, wasm } = await initWasm();
        console.log('WASM Test:', testConstant);
        // Make wasm instance available globally and in store
        window.redgoldWasm = wasm;
        store.state.wasm = wasm;
        */
        
// Initialize wallet connection
console.log('Wallet connection utilities initialized');
        
        // Mount app after initialization
        app.use(router)
        app.use(store)
        app.mount('#app')
    } catch (error) {
        console.error('Failed to initialize app:', error);
        // Mount app anyway to show error state
        app.use(router)
        app.use(store)
        app.mount('#app')
    }
};

initializeApp();
