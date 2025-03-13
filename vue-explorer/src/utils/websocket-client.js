// /**
//  * WebSocket client for Redgold API
//  * Connects to the same endpoint as the normal POST endpoint but with /v1/ws path
//  * Logs the number of bytes received in the response
//  */

// import { store } from '../store';

// class RedgoldWebSocketClient {
//   constructor() {
//     this.socket = null;
//     this.isConnected = false;
//     this.url = null;
//     this.reconnectAttempts = 0;
//     this.maxReconnectAttempts = 5;
//     this.reconnectDelay = 2000; // 2 seconds
//   }

//   /**
//    * Get the appropriate WebSocket URL based on the current hostname
//    * @returns {string} WebSocket URL
//    */
//   getWebSocketUrl() {
//     let baseUrl = "wss://api.redgold.io";
//     const hostname = window.location.hostname;

//     if (hostname.includes('dev') || hostname.includes('localhost')) {
//       baseUrl = "wss://dev.api.redgold.io";
//     } else if (hostname.includes('staging')) {
//       baseUrl = "wss://staging.api.redgold.io";
//     } else if (hostname.includes('test')) {
//       baseUrl = "wss://test.api.redgold.io";
//     }

//     return `${baseUrl}/v1/ws`;
//   }

//   /**
//    * Connect to the WebSocket server
//    */
//   connect() {
//     if (this.socket && (this.socket.readyState === WebSocket.OPEN || this.socket.readyState === WebSocket.CONNECTING)) {
//       console.log('WebSocket is already connected or connecting');
//       return;
//     }

//     this.url = this.getWebSocketUrl();
//     console.log(`Connecting to WebSocket at ${this.url}`);
    
//     try {
//       this.socket = new WebSocket(this.url);
      
//       this.socket.onopen = this.handleOpen.bind(this);
//       this.socket.onmessage = this.handleMessage.bind(this);
//       this.socket.onclose = this.handleClose.bind(this);
//       this.socket.onerror = this.handleError.bind(this);
//     } catch (error) {
//       console.error('Error creating WebSocket connection:', error);
//     }
//   }

//   /**
//    * Handle WebSocket open event
//    */
//   handleOpen() {
//     console.log('WebSocket connection established');
//     this.isConnected = true;
//     this.reconnectAttempts = 0;
    
//     // Store connection status in Vuex store if needed
//     if (store && store.commit) {
//       store.commit('setWebSocketConnected', true);
//     }
    
//     // Send subscribe message if WASM is loaded
//     this.sendSubscribeMessage();
//   }
  
//   /**
//    * Send a subscribe message to the server
//    */
//   sendSubscribeMessage() {
//     if (!this.socket || this.socket.readyState !== WebSocket.OPEN) {
//       console.warn('Cannot send subscribe message: WebSocket is not open');
//       return;
//     }
    
//     if (!window.redgoldWasm || !window.redgoldWasm.get_subscribe_message) {
//       console.warn('Cannot send subscribe message: WASM module or get_subscribe_message function not available');
//       return;
//     }
    
//     try {
//       // Get config data from store
//       const configData = store.getters.getConfigData;
//       const configDataStr = JSON.stringify(configData || {});
      
//       // Get wallet address from store
//       const walletAddress = store.getters.getWalletAddress;
//       const walletAddresses = walletAddress ? [walletAddress] : [];
      
//       // Create subscribe message using WASM function
//       const subscribeMessage = window.redgoldWasm.get_subscribe_message(configDataStr, walletAddresses);
      
//       console.log('Sending subscribe message to WebSocket server');
//       this.socket.send(subscribeMessage);
//     } catch (error) {
//       console.error('Error sending subscribe message:', error);
//     }
//   }

//   /**
//    * Handle WebSocket message event
//    * @param {MessageEvent} event - The message event
//    */
//   handleMessage(event) {
//     try {
      
//       if (event.data instanceof Blob) {
//         // Log the size of the binary data
//         // console.log(`Received binary WebSocket message: ${event.data.size} bytes`);
        
//         // Store the message size in Vuex store if needed
//         if (store && store.commit) {
//           store.commit('setLastWebSocketMessageSize', event.data.size);
//         }
        
//         // Read the blob data and convert it to JSON using WASM
//         const reader = new FileReader();
//         reader.onload = () => {
//           try {
//             const arrayBuffer = reader.result;
            
//             // Check if WASM module is loaded
//             if (window.redgoldWasm) {
//               // Try with the CSV function
//               if (window.redgoldWasm.proto_hex_to_json) {
//                 try {
//                   // console.log('Trying proto_hex_to_json...');
                  
//                   // convert to hex string
//                   const hexString = Array.from(new Uint8Array(arrayBuffer))
//                     .map(byte => byte.toString(16).padStart(2, '0'))
//                     .join('');

//                   // console.log('Hex string:', hexString);
                  
//                   const jsonString = window.redgoldWasm.proto_hex_to_json(hexString);
//                   const jsonObject = JSON.parse(jsonString);
//                   // console.log('Success with proto_hex_to_json:', jsonObject);
//                 } catch (wasmError) {
//                   console.error('Error with proto_hex_to_json:', wasmError);
//                   // console.log('Binary data that caused the error:', Array.from(uint8Array).slice(0, 100));
//                 }
//               } else {
//                 console.warn('proto_hex_to_json function not available');
//               }
              
//               // Log the binary data for reference
//               // console.log('Binary WebSocket data:', Array.from(uint8Array).slice(0, 100));
              
//               // Store error in Vuex store if needed
//               if (store && store.commit) {
//                 store.commit('setWebSocketError', 'Testing both WASM functions');
//               }
//             } else {
//               console.warn('WASM module not loaded or proto_bytes_to_json function not available');
//             }
//           } catch (error) {
//             console.error('Error processing WebSocket binary message:', error);
//           }
//         };
//         reader.readAsArrayBuffer(event.data);
//       } else {
//         // Handle text data
//         // console.log(`Received WebSocket message: ${event.data.length} bytes`);
//         console.log('Message content:', event.data);
        
//         // Store the message size in Vuex store if needed
//         if (store && store.commit) {
//           store.commit('setLastWebSocketMessageSize', event.data.length);
//         }
//       }
//     } catch (error) {
//       console.error('Error handling WebSocket message:', error);
//     }
//   }

//   /**
//    * Handle WebSocket close event
//    * @param {CloseEvent} event - The close event
//    */
//   handleClose(event) {
//     console.log(`WebSocket connection closed: ${event.code} ${event.reason}`);
//     this.isConnected = false;
    
//     // Store connection status in Vuex store if needed
//     if (store && store.commit) {
//       store.commit('setWebSocketConnected', false);
//     }
    
//     // Attempt to reconnect if not closed cleanly and we haven't exceeded max attempts
//     if (!event.wasClean && this.reconnectAttempts < this.maxReconnectAttempts) {
//       this.reconnectAttempts++;
//       console.log(`Attempting to reconnect (${this.reconnectAttempts}/${this.maxReconnectAttempts})...`);
//       setTimeout(() => this.connect(), this.reconnectDelay);
//     }
//   }

//   /**
//    * Handle WebSocket error event
//    * @param {Event} error - The error event
//    */
//   handleError(error) {
//     console.error('WebSocket error:', error);
    
//     // Store error in Vuex store if needed
//     if (store && store.commit) {
//       store.commit('setWebSocketError', error.message || 'Unknown WebSocket error');
//     }
//   }

//   /**
//    * Disconnect from the WebSocket server
//    */
//   disconnect() {
//     if (this.socket) {
//       console.log('Closing WebSocket connection');
//       this.socket.close();
//       this.socket = null;
//       this.isConnected = false;
      
//       // Store connection status in Vuex store if needed
//       if (store && store.commit) {
//         store.commit('setWebSocketConnected', false);
//       }
//     }
//   }
// }

// // Create a singleton instance
// const webSocketClient = new RedgoldWebSocketClient();

// export default webSocketClient;
