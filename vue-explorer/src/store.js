// store.js
import {createStore} from 'vuex';

export const store = createStore({
    state: {
        btcExchangeRate: 30000.0, // Default value
        ethExchangeRate: 2000.0, // Default value
        wasm: null, // WASM module instance
        wasmError: null, // Any WASM loading errors
        walletConnected: false, // Whether a wallet is connected
        walletSkipped: false, // Whether the user skipped wallet connection
        walletAddress: null, // Connected wallet address
        walletChainId: null, // Connected wallet chain ID
        walletType: null, // Type of connected wallet (metamask, phantom, walletconnect, etc.)
        walletInitialized: false, // Whether wallet state has been initialized from localStorage,
        
        // Portfolio management
        activePortfolio: null,
        portfolios: [
            { id: '1', name: 'Balanced Growth Portfolio' },
            { id: '2', name: 'Conservative Portfolio' },
            { id: '3', name: 'Aggressive Growth Portfolio' }
        ],
        
        // Identity management
        activeIdentity: null,
        identities: [
            { id: '1', name: 'Personal' },
            { id: '2', name: 'Business' }
        ],
        
        // Account management
        activeAccount: null,
        accounts: [
            { id: '1', identityId: '1', name: 'Main Account' },
            { id: '2', identityId: '1', name: 'Savings' },
            { id: '3', identityId: '2', name: 'Operations' },
            { id: '4', identityId: '2', name: 'Investment' }
        ]
    },
    getters: {
        // Getter for btcExchangeRate
        getBtcExchangeRate: (state) => {
            return state.btcExchangeRate;
        },
        getEthExchangeRate: (state) => {
            return state.ethExchangeRate;
        },
        getWasm: (state) => {
            return state.wasm;
        },
        getWasmError: (state) => {
            return state.wasmError;
        },
        isWalletConnected: (state) => {
            return state.walletConnected;
        },
        isWalletSkipped: (state) => {
            return state.walletSkipped;
        },
        shouldShowWalletConnect: (state) => {
            return !state.walletConnected && !state.walletSkipped;
        },
        getWalletAddress: (state) => {
            return state.walletAddress;
        },
        getWalletChainId: (state) => {
            return state.walletChainId;
        },
        getWalletType: (state) => {
            return state.walletType;
        },
        isWalletInitialized: (state) => {
            return state.walletInitialized;
        },
        
        // Portfolio getters
        getActivePortfolio: (state) => {
            return state.activePortfolio;
        },
        getPortfolios: (state) => {
            return state.portfolios;
        },
        
        // Identity getters
        getActiveIdentity: (state) => {
            return state.activeIdentity;
        },
        getIdentities: (state) => {
            return state.identities;
        },
        
        // Account getters
        getActiveAccount: (state) => {
            return state.activeAccount;
        },
        getAccounts: (state) => {
            return state.accounts;
        },
        getAccountsByIdentity: (state) => (identityId) => {
            return state.accounts.filter(account => account.identityId === identityId);
        }
    },
    mutations: {
        // Mutation (setter) for btcExchangeRate
        setBtcExchangeRate(state, rate) {
            state.btcExchangeRate = rate;
        },
        setEthExchangeRate(state, rate) {
            state.ethExchangeRate = rate;
        },
        setWasm(state, instance) {
            state.wasm = instance;
            state.wasmError = null;
        },
        setWasmError(state, error) {
            state.wasmError = error;
            state.wasm = null;
        },
        setWalletConnected(state, isConnected) {
            state.walletConnected = isConnected;
            if (isConnected) {
                state.walletSkipped = false;
            }
        },
        setWalletSkipped(state, isSkipped) {
            state.walletSkipped = isSkipped;
        },
        setWalletAddress(state, address) {
            state.walletAddress = address;
        },
        setWalletChainId(state, chainId) {
            state.walletChainId = chainId;
        },
        setWalletType(state, type) {
            state.walletType = type;
        },
        setWalletInitialized(state, isInitialized) {
            state.walletInitialized = isInitialized;
        },
        
        // Portfolio mutations
        setActivePortfolio(state, portfolio) {
            state.activePortfolio = portfolio;
        },
        addPortfolio(state, portfolio) {
            state.portfolios.push(portfolio);
        },
        
        // Identity mutations
        setActiveIdentity(state, identity) {
            state.activeIdentity = identity;
            // When changing identity, reset active account
            state.activeAccount = null;
        },
        addIdentity(state, identity) {
            state.identities.push(identity);
        },
        
        // Account mutations
        setActiveAccount(state, account) {
            state.activeAccount = account;
        },
        addAccount(state, account) {
            state.accounts.push(account);
        }
    },
    actions: {
        // // Optional: Async action that could fetch and then commit the new rate
        // async fetchAndSetBtcExchangeRate({ commit }) {
        //     // Example using a fictional API endpoint
        //     // const response = await axios.get('https://api.example.com/btcRate');
        //     // commit('setBtcExchangeRate', response.data.rate);
        // }
    }
});

export default store;
