// wallet-connect.js
import EthereumProvider from '@walletconnect/ethereum-provider';
import { store } from '../store';
import { createApp, h } from 'vue';
import WalletSelectModal from '../components/WalletSelectModal.vue';

// Get the WalletConnect project ID from environment variables
// For development, you can set this in a .env file in the project root
// For production, set it in your deployment environment
const projectId = process.env.VUE_APP_WALLETCONNECT_PROJECT_ID || 
                 // Your project ID from WalletConnect Cloud
                 'your_project_id_here';

// Supported chains
const chains = [1, 11155111]; // Ethereum Mainnet and Sepolia

// Function to show wallet selection modal
const showWalletSelectionModal = () => {
  return new Promise((resolve) => {
    // Create a div to mount the modal
    const modalContainer = document.createElement('div');
    document.body.appendChild(modalContainer);
    
    // Create the modal app
    const modalApp = createApp({
      render() {
        return h(WalletSelectModal, {
          isVisible: true,
          onClose: () => {
            // User closed the modal without selecting a wallet
            modalApp.unmount();
            document.body.removeChild(modalContainer);
            resolve({ cancelled: true });
          },
          onSelect: (walletId) => {
            // User selected a wallet
            modalApp.unmount();
            document.body.removeChild(modalContainer);
            resolve({ walletId });
          }
        });
      }
    });
    
    // Mount the app to the container
    modalApp.mount(modalContainer);
  });
};

// Function to connect to MetaMask
const connectMetamask = async () => {
  try {
    console.log('Connecting to MetaMask...');
    
    // Request accounts
    const accounts = await window.ethereum.request({ method: 'eth_requestAccounts' });
    const chainId = await window.ethereum.request({ method: 'eth_chainId' });
    
    if (accounts && accounts.length > 0) {
      // Update the store
      store.commit('setWalletConnected', true);
      store.commit('setWalletAddress', accounts[0]);
      store.commit('setWalletChainId', parseInt(chainId, 16));
      store.commit('setWalletType', 'metamask');
      
      // Set up event listeners
      window.ethereum.on('accountsChanged', (newAccounts) => {
        if (newAccounts.length === 0) {
          // User disconnected
          disconnectWallet();
        } else {
          store.commit('setWalletAddress', newAccounts[0]);
        }
      });
      
      window.ethereum.on('chainChanged', (newChainId) => {
        store.commit('setWalletChainId', parseInt(newChainId, 16));
      });
      
      window.ethereum.on('disconnect', () => {
        disconnectWallet();
      });
      
      // Store the provider for later use
      window.walletProvider = window.ethereum;
      
      return {
        success: true,
        address: accounts[0],
        chainId: parseInt(chainId, 16),
        walletType: 'metamask'
      };
    }
    
    return { success: false };
  } catch (error) {
    console.error('Error connecting to MetaMask:', error);
    return { 
      success: false, 
      error: error.message 
    };
  }
};

// Function to connect to Phantom
const connectPhantom = async () => {
  try {
    console.log('Connecting to Phantom...');
    
    // Connect to Phantom
    const response = await window.solana.connect();
    const publicKey = response.publicKey.toString();
    
    if (publicKey) {
      // Update the store
      store.commit('setWalletConnected', true);
      store.commit('setWalletAddress', publicKey);
      store.commit('setWalletChainId', 'solana'); // Using string for Solana
      store.commit('setWalletType', 'phantom');
      
      // Set up event listeners
      window.solana.on('disconnect', () => {
        disconnectWallet();
      });
      
      window.solana.on('accountChanged', () => {
        // Refresh connection when account changes
        disconnectWallet();
        connectWallet().catch(console.error);
      });
      
      // Store the provider for later use
      window.walletProvider = window.solana;
      
      return {
        success: true,
        address: publicKey,
        chainId: 'solana',
        walletType: 'phantom'
      };
    }
    
    return { success: false };
  } catch (error) {
    console.error('Error connecting to Phantom:', error);
    return { 
      success: false, 
      error: error.message 
    };
  }
};

// Function to connect to WalletConnect
const connectWalletConnect = async () => {
  try {
    console.log('Connecting to WalletConnect...');
    
    // Initialize the Ethereum provider
    const provider = await EthereumProvider.init({
      projectId,
      showQrModal: true,
      chains,
      methods: ['eth_sendTransaction', 'personal_sign'],
      events: ['chainChanged', 'accountsChanged'],
      metadata: {
        name: 'Redgold Explorer',
        description: 'Redgold Explorer Application',
        url: window.location.origin,
        icons: [`${window.location.origin}/favicon.ico`]
      }
    });

    // Connect the provider
    await provider.connect();
    
    // Get the accounts
    const accounts = await provider.request({ method: 'eth_accounts' });
    const chainId = await provider.request({ method: 'eth_chainId' });
    
    if (accounts && accounts.length > 0) {
      // Update the store
      store.commit('setWalletConnected', true);
      store.commit('setWalletAddress', accounts[0]);
      store.commit('setWalletChainId', parseInt(chainId, 16));
      store.commit('setWalletType', 'walletconnect');
      
      // Set up event listeners
      provider.on('accountsChanged', (newAccounts) => {
        if (newAccounts.length === 0) {
          // User disconnected
          disconnectWallet();
        } else {
          store.commit('setWalletAddress', newAccounts[0]);
        }
      });
      
      provider.on('chainChanged', (newChainId) => {
        store.commit('setWalletChainId', parseInt(newChainId, 16));
      });
      
      provider.on('disconnect', () => {
        disconnectWallet();
      });
      
      // Store the provider for later use
      window.walletProvider = provider;
      
      return {
        success: true,
        address: accounts[0],
        chainId: parseInt(chainId, 16),
        walletType: 'walletconnect'
      };
    }
    
    return { success: false };
  } catch (error) {
    console.error('Error connecting to WalletConnect:', error);
    return { 
      success: false, 
      error: error.message 
    };
  }
};

// Main connect wallet function
export const connectWallet = async () => {
  try {
    // Show wallet selection modal
    const result = await showWalletSelectionModal();
    
    // If user cancelled, return
    if (result.cancelled) {
      return { success: false, cancelled: true };
    }
    
    console.log('Selected wallet:', result.walletId);
    
    // Connect to selected wallet
    switch (result.walletId) {
      case 'metamask':
        return await connectMetamask();
      case 'phantom':
        return await connectPhantom();
      case 'walletconnect':
        return await connectWalletConnect();
      default:
        return { success: false, error: 'Unknown wallet type' };
    }
  } catch (error) {
    console.error('Error connecting wallet:', error);
    return { 
      success: false, 
      error: error.message 
    };
  }
};

// Function to disconnect wallet
export const disconnectWallet = async () => {
  try {
    if (window.walletProvider) {
      const walletType = store.getters.getWalletType;
      
      if (walletType === 'phantom') {
        // Phantom disconnect
        await window.walletProvider.disconnect();
      } else if (walletType === 'walletconnect') {
        // WalletConnect disconnect
        await window.walletProvider.disconnect();
        
        // Remove event listeners
        window.walletProvider.removeAllListeners();
      }
      // For MetaMask, we don't need to explicitly disconnect
      
      // Clear the provider
      window.walletProvider = null;
    }
    
    // Update the store
    store.commit('setWalletConnected', false);
    store.commit('setWalletAddress', null);
    store.commit('setWalletChainId', null);
    store.commit('setWalletType', null);
    
    return { success: true };
  } catch (error) {
    console.error('Error disconnecting wallet:', error);
    return { 
      success: false, 
      error: error.message 
    };
  }
};

// Function to check if wallet is connected
export const isWalletConnected = () => {
  return store.getters.isWalletConnected;
};
