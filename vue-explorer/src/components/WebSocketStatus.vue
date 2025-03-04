<template>
  <div class="websocket-status">
    <div class="status-indicator" :class="{ 'connected': isConnected, 'disconnected': !isConnected }">
      <span class="status-dot"></span>
      <span class="status-text">WebSocket: {{ isConnected ? 'Connected' : 'Disconnected' }}</span>
    </div>
    <div v-if="isConnected" class="message-info">
      <span>Last message size: {{ lastMessageSize }} bytes</span>
    </div>
    <div v-if="webSocketError" class="error-info">
      <span>Error: {{ webSocketError }}</span>
    </div>
  </div>
</template>

<script>
import { mapGetters } from 'vuex';
import webSocketClient from '../utils/websocket-client';

export default {
  name: 'WebSocketStatus',
  computed: {
    ...mapGetters({
      isConnected: 'isWebSocketConnected',
      lastMessageSize: 'getLastWebSocketMessageSize',
      webSocketError: 'getWebSocketError'
    })
  },
  methods: {
    reconnect() {
      webSocketClient.connect();
    }
  }
}
</script>

<style scoped>
.websocket-status {
  padding: 10px;
  border-radius: 4px;
  background-color: #1a1a1a;
  margin-bottom: 10px;
  font-size: 14px;
}

.status-indicator {
  display: flex;
  align-items: center;
  margin-bottom: 5px;
}

.status-dot {
  display: inline-block;
  width: 10px;
  height: 10px;
  border-radius: 50%;
  margin-right: 8px;
}

.connected .status-dot {
  background-color: #4CAF50; /* Green */
}

.disconnected .status-dot {
  background-color: #F44336; /* Red */
}

.message-info, .error-info {
  margin-left: 18px;
  font-size: 12px;
}

.error-info {
  color: #F44336; /* Red */
}
</style>
