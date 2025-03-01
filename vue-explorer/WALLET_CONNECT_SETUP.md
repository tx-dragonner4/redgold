# WalletConnect Setup Guide

This guide explains how to set up and use WalletConnect in the Redgold Explorer application.

## What is WalletConnect?

WalletConnect is an open protocol that allows your DApp to securely connect to and interact with multiple blockchain wallets. It's a standard used by most major crypto wallets, making it easy for users to connect their preferred wallet to your application.

## Getting Your Own WalletConnect Project ID

The current implementation uses environment variables to securely store your WalletConnect project ID. For production use, you should obtain your own project ID:

1. Visit [WalletConnect Cloud](https://cloud.walletconnect.com/) and sign up for an account
2. Create a new project
3. Copy your project ID
4. Set up your project ID using one of the following methods:

### Method 1: Using a .env file (Development)

Create a `.env` file in the root of your project with the following content:

```
VUE_APP_WALLETCONNECT_PROJECT_ID=your_project_id_here
```

### Method 2: Setting environment variables (Production)

For production deployments, set the environment variable in your hosting environment:

```bash
# Example for a Node.js server
export VUE_APP_WALLETCONNECT_PROJECT_ID=your_project_id_here
```

### Method 3: Directly in the code (Not recommended for production)

If you're just testing locally and don't want to set up environment variables, you can replace the placeholder in `src/utils/wallet-connect.js`:

```javascript
const projectId = process.env.VUE_APP_WALLETCONNECT_PROJECT_ID || 
                 // Fallback for development only - DO NOT use in production
                 'REPLACE_WITH_YOUR_PROJECT_ID';
```

> **Security Note**: Never commit your actual project ID to your source code repository. Always use environment variables for sensitive information in production environments.

## Supported Wallets

The current implementation supports connecting to any WalletConnect v2 compatible wallet, including:

- MetaMask
- Rainbow
- Trust Wallet
- Coinbase Wallet
- And many more

## Supported Chains

The current implementation supports the following chains:

- Ethereum Mainnet (Chain ID: 1)
- Ethereum Sepolia Testnet (Chain ID: 11155111)

To add support for additional chains, modify the `chains` array in the `EthereumProvider.init()` call in `src/utils/wallet-connect.js`:

```javascript
const provider = await EthereumProvider.init({
  projectId,
  showQrModal: true,
  chains: [1, 11155111, 137], // Added Polygon (137)
  methods: ['eth_sendTransaction', 'personal_sign'],
  events: ['chainChanged', 'accountsChanged'],
});
```

## How It Works

1. When a user clicks the "Connect" button, the WalletConnect modal appears
2. The user can scan the QR code with their mobile wallet or connect with a desktop wallet
3. Once connected, the wallet address and chain ID are stored in the Vuex store
4. The application can then use this information to display the user's portfolio and allow them to interact with the blockchain

## Disconnecting

To disconnect a wallet, you can call the `disconnectWallet()` function from `src/utils/wallet-connect.js`. This will:

1. Disconnect the WalletConnect session
2. Clear the wallet information from the Vuex store
3. Reset the UI to the disconnected state

## Troubleshooting

If you encounter issues with WalletConnect:

1. Make sure you're using a valid project ID
2. Check that your wallet supports WalletConnect v2
3. Ensure you're connected to the internet
4. Try clearing your browser cache and reloading the page
5. Verify that your environment variables are correctly set

## Additional Resources

- [WalletConnect Documentation](https://docs.walletconnect.com/)
- [Ethereum Provider Documentation](https://docs.walletconnect.com/2.0/javascript/providers/ethereum)
- [WalletConnect Cloud Dashboard](https://cloud.walletconnect.com/)
