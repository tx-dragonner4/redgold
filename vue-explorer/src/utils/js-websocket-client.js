/**
 * JavaScript-based WebSocket client for Redgold API
 * Uses the JavaScript WebSocket API with WASM for message processing
 */

import { store } from '../store';

class JsWebSocketClient {
  constructor() {
    this.isConnected = false;
    this.socket = null;
    this.url = null;
    this.reconnectAttempts = 0;
    this.maxReconnectAttempts = 5;
    this.reconnectDelay = 2000; // 2 seconds
    this.pendingSubscribe = false; // Flag to indicate a pending subscribe message
    this.messageQueue = []; // Queue of messages waiting to be sent
  }

  /**
   * Initialize the WebSocket client
   * This should be called after the WASM module is loaded
   */
  initialize() {
    if (!window.redgoldWasm) {
      console.error('Cannot initialize WebSocket client: WASM module not loaded');
      return false;
    }
    
    // Check if the required WebSocket functions are available
    if (!window.redgoldWasm.js_ws_get_url || 
        !window.redgoldWasm.js_ws_process_message || 
        !window.redgoldWasm.js_ws_set_connected) {
      console.error('WebSocket functions not available in WASM module');
      return false;
    }

    return true;
  }

  /**
   * Connect to the WebSocket server
   */
  connect() {
    if (!window.redgoldWasm) {
      console.error('Cannot connect: WASM module not loaded');
      return;
    }
    
    // Check if already connected
    if (this.isConnected && this.socket && this.socket.readyState === WebSocket.OPEN) {
      console.log('WebSocket is already connected');
      return;
    }
    
    // Get the WebSocket URL from WASM
    try {
      this.url = window.redgoldWasm.js_ws_get_url();
      
      // Ensure URL is a string
      if (typeof this.url !== 'string') {
        console.error('WebSocket URL is not a string:', this.url);
        
        // Fallback to default
        this.url = this.getWebSocketUrl();
      }
      
      console.log(`Connecting to WebSocket at ${this.url}`);
    } catch (error) {
      console.error('Error getting WebSocket URL:', error);
      this.url = this.getWebSocketUrl(); // Fallback to our own URL generation
    }
    
    try {
      // Create the WebSocket connection
      this.socket = new WebSocket(this.url);
      
      // Set the binary type to ArrayBuffer to handle binary messages
      this.socket.binaryType = 'arraybuffer';
      
      // Set up event handlers
      this.socket.onopen = this.handleOpen.bind(this);
      this.socket.onmessage = this.handleMessage.bind(this);
      this.socket.onclose = this.handleClose.bind(this);
      this.socket.onerror = this.handleError.bind(this);
      
    } catch (error) {
      console.error('Error creating WebSocket connection:', error);
      
      // Store error in Vuex store if needed
      if (store && store.commit) {
        store.commit('setWebSocketError', error.message || 'Unknown WebSocket error');
      }
    }
  }

  /**
   * Get the appropriate WebSocket URL based on the current hostname
   * @returns {string} WebSocket URL
   */
  getWebSocketUrl() {
    let baseUrl = "wss://api.redgold.io";
    const hostname = window.location.hostname;

    if (hostname.includes('dev') || hostname.includes('localhost')) {
      baseUrl = "wss://dev.api.redgold.io";
    } else if (hostname.includes('staging')) {
      baseUrl = "wss://staging.api.redgold.io";
    } else if (hostname.includes('test')) {
      baseUrl = "wss://test.api.redgold.io";
    }

    return `${baseUrl}/v1/ws`;
  }

  /**
   * Handle WebSocket open event
   */
  handleOpen() {
    console.log('WebSocket connection opened');
    this.isConnected = true;
    this.reconnectAttempts = 0;
    
    // Update the connected status in WASM
    if (window.redgoldWasm && window.redgoldWasm.js_ws_set_connected) {
      window.redgoldWasm.js_ws_set_connected(true);
    }
    
    // Store connection status in Vuex store
    if (store && store.commit) {
      store.commit('setWebSocketConnected', true);
    }
    
    // Process any pending messages in the queue
    this.processMessageQueue();
    
    // Send subscribe message if there's a pending one
    if (this.pendingSubscribe) {
      this.sendSubscribeMessage();
      this.pendingSubscribe = false;
    }
    
    // Check if wallet is initialized and connected
    if (store && store.getters.isWalletInitialized) {
      // If wallet is connected or config has saved addresses, send subscribe message
      const configData = store.getters.getConfigData;
      const walletAddress = store.getters.getWalletAddress;
      
      if (walletAddress || (configData && configData.local && configData.local.saved_addresses && configData.local.saved_addresses.length > 0)) {
        // Send subscribe message
        this.sendSubscribeMessage();
        
        // Update balance immediately after reconnect
        if (walletAddress && window.redgoldWasm && window.redgoldWasm.js_ws_get_address_balance) {
          try {
            const balance = window.redgoldWasm.js_ws_get_address_balance(walletAddress);
            if (balance !== undefined) {
              const balanceUsd = parseFloat(balance) * 100;
              store.commit('setWalletBalance', balanceUsd);
            }
          } catch (error) {
            console.error('Error getting wallet balance after reconnect:', error);
          }
        }
      }
    } else {
      // Set flag to check again when wallet is initialized
      this.pendingSubscribe = true;
    }
  }
  
  /**
   * Process any pending messages in the queue
   */
  processMessageQueue() {
    if (!this.isConnected || !this.socket || this.socket.readyState !== WebSocket.OPEN) {
      return;
    }
    
    while (this.messageQueue.length > 0) {
      const message = this.messageQueue.shift();
      this.sendMessageNow(message);
    }
  }
  
  /**
   * Send a message immediately
   * @param {string|ArrayBuffer} message - The message to send
   * @returns {boolean} Whether the message was sent
   */
  sendMessageNow(message) {
    if (!this.isConnected || !this.socket || this.socket.readyState !== WebSocket.OPEN) {
      // Queue the message if not connected
      this.messageQueue.push(message);
      return false;
    }
    
    try {
      this.socket.send(message);
      return true;
    } catch (error) {
      console.error('Error sending message:', error);
      return false;
    }
  }
  
  /**
   * Send a message to the WebSocket server
   * @param {string|ArrayBuffer} message - The message to send
   * @returns {boolean} Whether the message was sent or queued
   */
  sendMessage(message) {
    if (!this.isConnected || !this.socket || this.socket.readyState !== WebSocket.OPEN) {
      // Queue the message if not connected
      this.messageQueue.push(message);
      return false;
    }
    
    return this.sendMessageNow(message);
  }
  
  /**
   * Send a subscribe message to the server
   */
  sendSubscribeMessage() {
    if (!window.redgoldWasm) {
      console.warn('Cannot send subscribe message: WASM module not available');
      this.pendingSubscribe = true; // Set flag to send message when WASM is available
      return false;
    }
    
    // Check if WebSocket is connected before attempting to send
    if (!this.isConnected || !this.socket || this.socket.readyState !== WebSocket.OPEN) {
      console.warn('Cannot send subscribe message: WebSocket is not connected');
      this.pendingSubscribe = true; // Set flag to send message when connected
      return false;
    }
    
    try {
      // Get config data from store
      const configData = store.getters.getConfigData;
      
      // Serialize configData to JSON
      const configDataStr = JSON.stringify(configData || {});
      
      // Get wallet address from store
      const walletAddress = store.getters.getWalletAddress;
      
      // Create subscribe message using WASM function
      if (window.redgoldWasm.js_ws_create_subscribe) {
        // Call the WASM function to get the binary message
        try {
          const binaryMessage = window.redgoldWasm.js_ws_create_subscribe(
            configDataStr,
            walletAddress || ""
          );
          
          // Check if we got a valid binary message
          if (!binaryMessage || !(binaryMessage instanceof Uint8Array)) {
            console.error('Invalid binary message from js_ws_create_subscribe');
            return false;
          }
          
          // Send the binary message through the WebSocket
          console.log('Created subscribe message, sending binary data...');
          this.socket.send(binaryMessage);
          return true;
        } catch (innerError) {
          console.error('Error in js_ws_create_subscribe:', innerError);
          // Schedule a retry after a short delay
          setTimeout(() => {
            if (this.isConnected && this.socket && this.socket.readyState === WebSocket.OPEN) {
              console.log('Retrying subscribe message...');
              this.sendSubscribeMessage();
            } else {
              this.pendingSubscribe = true;
            }
          }, 2000);
          return false;
        }
      } else {
        console.warn('js_ws_create_subscribe function not available');
        return false;
      }
    } catch (error) {
      console.error('Error sending subscribe message:', error);
      // Schedule a retry after a short delay
      setTimeout(() => {
        if (this.isConnected && this.socket && this.socket.readyState === WebSocket.OPEN) {
          console.log('Retrying subscribe message after error...');
          this.sendSubscribeMessage();
        } else {
          this.pendingSubscribe = true;
        }
      }, 3000);
      return false;
    }
  }
  
  /**
   * Update WebSocket with config data and wallet address
   * This should be called when the wallet/config is first loaded
   */
  updateWithConfigAndWalletAddress() {
    console.log('Updating WebSocket with config data and wallet address');
    
    if (!window.redgoldWasm) {
      console.error('Cannot update WebSocket: WASM module not loaded');
      this.pendingSubscribe = true; // Set flag to send message when WASM is available
      return false;
    }
    
    // Check if the WebSocket is connected
    if (this.isConnected && this.socket && this.socket.readyState === WebSocket.OPEN) {
      // If connected, send subscribe message
      console.log('WebSocket is connected, sending subscribe message');
      return this.sendSubscribeMessage();
    } else {
      // If not connected, set flag to send message when connected
      console.log('WebSocket is not connected, will send subscribe message when connected');
      this.pendingSubscribe = true;
      
      // Try to connect if not already connected
      if (!this.isConnected) {
        console.log('Attempting to connect WebSocket...');
        this.connect();
      }
      
      return true;
    }
  }

  /**
   * Handle WebSocket message event
   * @param {MessageEvent} event - The message event
   */
  handleMessage(event) {
    if (!window.redgoldWasm || !window.redgoldWasm.js_ws_process_message) {
      console.error('Cannot process message: WASM module or function not available');
      return;
    }
    
    try {
      // Process the message using WASM
      const processedMessage = window.redgoldWasm.js_ws_process_message(event.data);
      
      // If the message was processed successfully, parse it as JSON
      if (processedMessage && processedMessage !== null) {
        try {
          // Parse the JSON if it's a string
          const data = typeof processedMessage === 'string' ? 
            JSON.parse(processedMessage) : processedMessage;
          
          // Store the message size in Vuex store
          if (store && store.commit) {
            store.commit('setLastWebSocketMessageSize', 
              event.data.length || 
              (typeof event.data === 'string' ? event.data.length : 0)
            );
          }
          
          // Process the message data (further handle the processed message if needed)
          this.processMessageData(data);
          
        } catch (error) {
          console.error('Error parsing processed message:', error);
        }
      }
    } catch (error) {
      console.error('Error handling WebSocket message:', error);
    }
  }
  
  /**
   * Process the message data and update the store accordingly
   * @param {Object} data - The parsed message data
   */
  processMessageData(data) {
    if (!data || !store) {
      return;
    }

    // Always update balance regardless of event type
    const walletAddress = store.getters.getWalletAddress;
    if (walletAddress && window.redgoldWasm && window.redgoldWasm.js_ws_get_address_balance) {
      try {
        const balance = window.redgoldWasm.js_ws_get_address_balance(walletAddress);
        if (balance !== undefined) {
          // Convert to USD (multiply by 100 as specified)
          const balanceUsd = parseFloat(balance) * 100;
          store.commit('setWalletBalance', balanceUsd);
        }
      } catch (error) {
        console.error('Error getting wallet balance:', error);
      }
    }

    // Log event type for debugging
    if (data.event_notify && data.event_notify.event && data.event_notify.event.PriceTime) {
      console.log('JS PRICE TIME EVENT FOUND');
    } else {
      console.log('JS NOT PRICETIME EVENT');
    }
  }
  
  /**
   * Get the balance for a specific address
   * @param {string} address - The address to get the balance for
   * @returns {number} The balance for the address
   */
  getAddressBalance(address) {
    if (!address || !window.redgoldWasm || !window.redgoldWasm.js_ws_get_address_balance) {
      return 0;
    }
    
    try {
      // Use the WASM function to get the balance for the address
      const balanceValue = window.redgoldWasm.js_ws_get_address_balance(address);
      
      // Convert to number if it's not already
      const balance = typeof balanceValue === 'number' ? 
        balanceValue : parseFloat(balanceValue.toString());
      
      return isNaN(balance) ? 0 : balance;
    } catch (error) {
      console.error('Error getting address balance:', error);
      return 0;
    }
  }
  
  /**
   * Get the address info for a specific address
   * @param {string} address - The address to get the info for
   * @returns {Object|null} The address info object or null if not found
   */
  getAddressInfo(address) {
    if (!address || !window.redgoldWasm || !window.redgoldWasm.js_ws_get_address_info) {
      return null;
    }
    
    try {
      // Use the WASM function to get the address info
      const addressInfoValue = window.redgoldWasm.js_ws_get_address_info(address);
      
      // If the result is null or undefined, return null
      if (!addressInfoValue) {
        return null;
      }
      
      // Parse the JSON string if it's a string
      if (typeof addressInfoValue === 'string') {
        return JSON.parse(addressInfoValue);
      }
      
      // Otherwise, return the object as is
      return addressInfoValue;
    } catch (error) {
      console.error('Error getting address info:', error);
      return null;
    }
  }

  /**
   * Handle WebSocket close event
   * @param {CloseEvent} event - The close event
   */
  handleClose(event) {
    console.log(`WebSocket connection closed: ${event.code} ${event.reason}`);
    this.isConnected = false;
    
    // Update the connected status in WASM
    if (window.redgoldWasm && window.redgoldWasm.js_ws_set_connected) {
      window.redgoldWasm.js_ws_set_connected(false);
    }
    
    // Store connection status in Vuex store
    if (store && store.commit) {
      store.commit('setWebSocketConnected', false);
    }
    
    // Attempt to reconnect if not closed cleanly and we haven't exceeded max attempts
    if (!event.wasClean && this.reconnectAttempts < this.maxReconnectAttempts) {
      this.reconnectAttempts++;
      console.log(`Attempting to reconnect (${this.reconnectAttempts}/${this.maxReconnectAttempts})...`);
      setTimeout(() => this.connect(), this.reconnectDelay);
    }
  }

  /**
   * Handle WebSocket error event
   * @param {Event} event - The error event
   */
  handleError(event) {
    console.error('WebSocket error:', event);
    
    // Store error in Vuex store
    if (store && store.commit) {
      store.commit('setWebSocketError', 'WebSocket error');
    }
  }

  /**
   * Disconnect from the WebSocket server
   */
  disconnect() {
    if (!this.socket) {
      return;
    }
    
    console.log('Closing WebSocket connection');
    
    try {
      this.socket.close();
    } catch (error) {
      console.error('Error closing WebSocket:', error);
    }
    
    this.isConnected = false;
    this.socket = null;
    
    // Update the connected status in WASM
    if (window.redgoldWasm && window.redgoldWasm.js_ws_set_connected) {
      window.redgoldWasm.js_ws_set_connected(false);
    }
    
    // Store connection status in Vuex store
    if (store && store.commit) {
      store.commit('setWebSocketConnected', false);
    }
  }

  /**
   * Check if the WebSocket is connected
   * @returns {boolean} Whether the WebSocket is connected
   */
  isWebSocketConnected() {
    return this.isConnected && this.socket && this.socket.readyState === WebSocket.OPEN;
  }
  
  /**
   * Reconnect to the WebSocket server
   * This method is called when the WASM module is reloaded
   */
  reconnect() {
    console.log('Reconnecting WebSocket after WASM reload...');
    
    // First disconnect if already connected
    this.disconnect();
    
    // Reset state
    this.isConnected = false;
    this.reconnectAttempts = 0;
    
    // Re-initialize
    const initialized = this.initialize();
    if (!initialized) {
      console.error('Failed to re-initialize WebSocket client with new WASM module');
      return;
    }
    
    // Connect with a slight delay to ensure everything is ready
    setTimeout(() => {
      this.connect();
      
      // Set flag to send subscribe message when connected
      this.pendingSubscribe = true;
    }, 500);
  }
}

// Create a singleton instance
const jsWebSocketClient = new JsWebSocketClient();

// Store reference to the client in the window object for easy access
window.jsWebSocketClient = jsWebSocketClient;

export default jsWebSocketClient;
