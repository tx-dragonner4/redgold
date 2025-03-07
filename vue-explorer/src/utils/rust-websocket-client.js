/**
 * Rust-based WebSocket client for Redgold API
 * Uses the Rust WASM implementation for WebSocket functionality
 */

import { store } from '../store';

class RustWebSocketClient {
  constructor() {
    this.isConnected = false;
    this.url = null;
    this.reconnectAttempts = 0;
    this.maxReconnectAttempts = 5;
    this.reconnectDelay = 2000; // 2 seconds
    this.wsState = null;
    this.pendingSubscribe = false; // Flag to indicate a pending subscribe message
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
    if (!window.redgoldWasm.ws_connect || 
        !window.redgoldWasm.ws_disconnect || 
        !window.redgoldWasm.ws_send || 
        !window.redgoldWasm.ws_is_connected) {
      console.error('WebSocket functions not available in WASM module');
      return false;
    }

    // Create a WebSocketState instance to track state
    if (window.redgoldWasm.WebSocketState) {
      this.wsState = new window.redgoldWasm.WebSocketState();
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
    if (window.redgoldWasm.ws_is_connected && window.redgoldWasm.ws_is_connected()) {
      console.log('WebSocket is already connected');
      return;
    }

    // Get the WebSocket URL
    let wsUrl;
    try {
      if (window.redgoldWasm.ws_get_url) {
        wsUrl = window.redgoldWasm.ws_get_url();
      } else {
        wsUrl = this.getWebSocketUrl();
      }
      
      // Ensure URL is a string
      if (typeof wsUrl !== 'string') {
        console.error('WebSocket URL is not a string:', wsUrl);
        wsUrl = this.getWebSocketUrl(); // Fallback to our own URL generation
      }
      
      this.url = wsUrl;
      console.log(`Connecting to WebSocket at ${this.url}`);
    } catch (error) {
      console.error('Error getting WebSocket URL:', error);
      this.url = this.getWebSocketUrl(); // Fallback to our own URL generation
      console.log(`Falling back to default WebSocket URL: ${this.url}`);
    }
    
    try {
      // Set up callbacks before connecting
      this.setupCallbacks();
      
      // Connect to the WebSocket server - ensure URL is a string
      if (!this.url || typeof this.url !== 'string') {
        throw new Error('Invalid WebSocket URL: ' + this.url);
      }
      
      const result = window.redgoldWasm.ws_connect(this.url);
      if (!result) {
        console.error('Failed to connect to WebSocket server');
      }
    } catch (error) {
      console.error('Error creating WebSocket connection:', error);
      
      // Store error in Vuex store if needed
      if (store && store.commit) {
        store.commit('setWebSocketError', error.message || 'Unknown WebSocket error');
      }
    }
  }

  /**
   * Set up WebSocket callbacks
   */
  setupCallbacks() {
    if (!window.redgoldWasm) {
      return;
    }

    // Set up onopen callback
    if (window.redgoldWasm.ws_set_on_open) {
      window.redgoldWasm.ws_set_on_open(this.handleOpen.bind(this));
    }
    
    // Set up onmessage callback
    if (window.redgoldWasm.ws_set_on_message) {
      window.redgoldWasm.ws_set_on_message(this.handleMessage.bind(this));
    }
    
    // Set up onclose callback
    if (window.redgoldWasm.ws_set_on_close) {
      window.redgoldWasm.ws_set_on_close(this.handleClose.bind(this));
    }
    
    // Set up onerror callback
    if (window.redgoldWasm.ws_set_on_error) {
      window.redgoldWasm.ws_set_on_error(this.handleError.bind(this));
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
    console.log('WebSocket connection established');
    this.isConnected = true;
    this.reconnectAttempts = 0;
    
    // Update WebSocketState if available
    if (this.wsState) {
      this.wsState.set_connected(true);
    }
    
    // Store connection status in Vuex store
    if (store && store.commit) {
      store.commit('setWebSocketConnected', true);
    }
    
    // Send subscribe message if there's a pending one or by default
    if (this.pendingSubscribe) {
      console.log('Sending pending subscribe message after connection established');
      this.sendSubscribeMessage();
      this.pendingSubscribe = false;
    } else {
      this.sendSubscribeMessage();
    }
  }
  
  /**
   * Send a subscribe message to the server
   */
  sendSubscribeMessage() {
    if (!window.redgoldWasm || !window.redgoldWasm.ws_send) {
      console.warn('Cannot send subscribe message: WASM module or ws_send function not available');
      return;
    }
    
    if (!window.redgoldWasm.ws_is_connected || !window.redgoldWasm.ws_is_connected()) {
      console.warn('Cannot send subscribe message: WebSocket is not connected');
      this.pendingSubscribe = true; // Set flag to send message when connected
      return;
    }
    
    try {
      // Get config data from store
      const configData = store.getters.getConfigData;
      const configDataStr = JSON.stringify(configData || {});
      
      // Get wallet address from store
      const walletAddress = store.getters.getWalletAddress;
      const walletAddresses = walletAddress ? [walletAddress] : [];
      
      // Create subscribe message using WASM function
      if (window.redgoldWasm.get_subscribe_message) {
        // Pass JsValue parameters
        const subscribeMessage = window.redgoldWasm.get_subscribe_message(configDataStr, walletAddresses);
        
        console.log('Sending subscribe message to WebSocket server');
        // Pass message as JsValue
        window.redgoldWasm.ws_send(subscribeMessage);
      } else {
        console.warn('get_subscribe_message function not available');
      }
    } catch (error) {
      console.error('Error sending subscribe message:', error);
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
      return false;
    }
    
    // Check if the WebSocket is connected
    const isConnected = this.isWebSocketConnected();
    
    if (isConnected) {
      // If connected, send subscribe message immediately
      console.log('WebSocket is connected, sending subscribe message immediately');
      this.sendSubscribeMessage();
    } else {
      // If not connected, set flag to send message when connected
      console.log('WebSocket is not connected, will send subscribe message when connected');
      this.pendingSubscribe = true;
    }
    
    return true;
  }

  /**
   * Handle WebSocket message event
   * @param {string} jsonData - The JSON data received from the WebSocket
   */
  handleMessage(jsonData) {
    try {
      // Parse the JSON data
      const data = JSON.parse(jsonData);
      console.log('Received processed WebSocket message:', data);
      
      // Update WebSocketState if available
      if (this.wsState) {
        this.wsState.set_last_message_size(jsonData.length);
      }
      
      // Store the message size in Vuex store
      if (store && store.commit) {
        store.commit('setLastWebSocketMessageSize', jsonData.length);
      }
      
      // Process the message data
      // This is where you would handle different message types
      // and update the store accordingly
      
    } catch (error) {
      console.error('Error handling WebSocket message:', error);
    }
  }

  /**
   * Handle WebSocket close event
   * @param {number} code - The close code
   * @param {string} reason - The close reason
   * @param {boolean} wasClean - Whether the connection was closed cleanly
   */
  handleClose(code, reason, wasClean) {
    console.log(`WebSocket connection closed: ${code} ${reason}`);
    this.isConnected = false;
    
    // Update WebSocketState if available
    if (this.wsState) {
      this.wsState.set_connected(false);
    }
    
    // Store connection status in Vuex store
    if (store && store.commit) {
      store.commit('setWebSocketConnected', false);
    }
    
    // Attempt to reconnect if not closed cleanly and we haven't exceeded max attempts
    if (!wasClean && this.reconnectAttempts < this.maxReconnectAttempts) {
      this.reconnectAttempts++;
      console.log(`Attempting to reconnect (${this.reconnectAttempts}/${this.maxReconnectAttempts})...`);
      setTimeout(() => this.connect(), this.reconnectDelay);
    }
  }

  /**
   * Handle WebSocket error event
   * @param {string} errorMessage - The error message
   */
  handleError(errorMessage) {
    console.error('WebSocket error:', errorMessage);
    
    // Update WebSocketState if available
    if (this.wsState) {
      this.wsState.set_error(errorMessage);
    }
    
    // Store error in Vuex store
    if (store && store.commit) {
      store.commit('setWebSocketError', errorMessage || 'Unknown WebSocket error');
    }
  }

  /**
   * Disconnect from the WebSocket server
   */
  disconnect() {
    if (!window.redgoldWasm || !window.redgoldWasm.ws_disconnect) {
      console.warn('Cannot disconnect: WASM module or ws_disconnect function not available');
      return;
    }
    
    console.log('Closing WebSocket connection');
    window.redgoldWasm.ws_disconnect();
    this.isConnected = false;
    
    // Update WebSocketState if available
    if (this.wsState) {
      this.wsState.set_connected(false);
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
    if (!window.redgoldWasm || !window.redgoldWasm.ws_is_connected) {
      return false;
    }
    
    return window.redgoldWasm.ws_is_connected();
  }
}

// Create a singleton instance
const rustWebSocketClient = new RustWebSocketClient();

export default rustWebSocketClient;
