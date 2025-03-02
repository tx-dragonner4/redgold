<template>
  <div class="wallet-status-container">
  <div class="wallet-status-container-inner">
    <div v-if="!isWalletConnected" class="wallet-status">
      {{ isExplorerRoute ? 'No wallet connected' : 'No wallet connected, showing demo view' }}
    </div>
    
    <div v-if="isWalletConnected" class="wallet-status connected">
      Wallet connected
    </div>
  </div>
  </div>
</template>

<script>
import { defineComponent, computed } from 'vue';
import { useStore } from 'vuex';

export default defineComponent({
  name: 'WalletStatus',
  props: {
    isExplorerRoute: {
      type: Boolean,
      required: true
    }
  },
  setup() {
    const store = useStore();
    const isWalletConnected = computed(() => store.getters.isWalletConnected);

    return {
      isWalletConnected
    };
  }
});
</script>

<style scoped>

.wallet-status-container-inner {
  display: flex;
  align-items: center;
  justify-content: center;
  margin-right: 10px;
  height: 30px; 
}

.wallet-status-container {
  display: flex;
  align-items: center;
  height: 100%;
  margin: 0;
  padding: 0;
  position: relative;
  top: 0;
  margin-top: 20px;
}

.wallet-status {
  background-color: rgba(255, 165, 0, 0.2);
  color: #ffa500;
  padding: 8px 8px;
  border-radius: 3px;
  font-size: .8rem;
  font-weight: 500;
  white-space: nowrap;
  display: flex;
  align-items: center;
  justify-content: center;
  height: 100%; /* Take full height of container */
}

.wallet-status.connected {
  background-color: rgba(0, 128, 0, 0.2);
  color: #00cc00;
}
</style>
