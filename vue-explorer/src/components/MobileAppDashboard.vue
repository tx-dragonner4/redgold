<template>
  <div id="mobile-app-dashboard">
    <div class="content-container">
      <div class="card text-white mt-3" style="background-color: #121212;">
        <div class="card-body">
          <h2 class="text-center mb-4">Mobile App Development Mode</h2>
          
          <div class="info-section p-3 border border-secondary rounded mb-4">
            <h4>Development Information</h4>
            <div class="info-item">
              <strong>Mode:</strong> Mobile App Development
            </div>
            <div class="info-item">
              <strong>WebSockets:</strong> Disabled
            </div>
            <div class="info-item">
              <strong>Environment:</strong> {{ currentEnvironment }}
            </div>
          </div>
          
          <div class="dashboard-main mb-4">
            <div class="row">
              <!-- Left Section: Balance and Buttons -->
              <div class="col-md-6">
                <!-- Microphone Permission Section -->
                <div class="mic-permission-section p-3 border border-secondary rounded mb-3">
                  <h4>Voice Assistant</h4>
                  <div class="permission-status mb-2">
                    <span>Microphone: </span>
                    <span :class="{'text-success': micPermission === 'granted', 'text-warning': micPermission === 'prompt', 'text-danger': micPermission === 'denied'}">
                      {{ micPermission }}
                    </span>
                  </div>
                  <div class="service-status mb-3">
                    <span>Background Service: </span>
                    <span :class="{'text-success': isServiceRunning, 'text-danger': !isServiceRunning}">
                      {{ isServiceRunning ? 'Running' : 'Stopped' }}
                    </span>
                  </div>
                  <div class="action-buttons">
                    <button class="btn btn-outline-light mb-2 w-100" @click="requestMicPermission">
                      Request Microphone Permission
                    </button>
                    <button v-if="!isServiceRunning" class="btn btn-outline-light mb-2 w-100" @click="startBackgroundService" :disabled="micPermission !== 'granted'">
                      Start Voice Assistant
                    </button>
                    <button v-else class="btn btn-outline-light mb-2 w-100" @click="stopBackgroundService">
                      Stop Voice Assistant
                    </button>
                  </div>
                </div>
                <div class="balance-section p-3 border border-secondary rounded d-flex flex-column">
                  <h4>Wallet</h4>
                  <div class="wallet-info mb-3">
                    <div v-if="isWalletConnected" class="wallet-balance">
                      <div class="balance-amount">{{ formatBalance(walletBalance) }} RDG</div>
                      <div class="balance-usd">(≈ ${{ formatBalance(walletBalanceUsd) }} USD)</div>
                    </div>
                    <div v-else class="wallet-not-connected">
                      Wallet not connected
                    </div>
                  </div>
                  
                  <div class="action-buttons">
                    <button class="btn btn-primary mb-2 w-100" @click="handleSend">Send</button>
                    <button class="btn btn-outline-light mb-2 w-100" @click="handleReceive">Receive</button>
                    <button class="btn btn-outline-light w-100" @click="handleTrade">Trade</button>
                  </div>
                </div>
              </div>
              
              <!-- Right Section: Development Controls -->
              <div class="col-md-6">
                <div class="dev-controls p-3 border border-secondary rounded h-100 d-flex flex-column">
                  <h4>Development Controls</h4>
                  <div class="control-item mb-2">
                    <button class="btn btn-outline-light w-100" @click="toggleDevMode">
                      Toggle Dev Mode
                    </button>
                  </div>
                  <div class="control-item mb-2">
                    <button class="btn btn-outline-light w-100" @click="goToExplorer">
                      Go to Explorer
                    </button>
                  </div>
                  <div class="control-item">
                    <button class="btn btn-outline-light w-100" @click="goToWallet">
                      Go to Wallet
                    </button>
                  </div>
                </div>
              </div>
            </div>
          </div>
          
          <!-- PWA Info Section -->
          <div class="pwa-info p-3 border border-secondary rounded">
            <h4>Mobile App Features</h4>
            <p>
              This app supports both PWA and native Android deployment with Capacitor.
              When deployed as a PWA, the app will function without native features.
              When deployed as a native Android app, the following features are available:
            </p>
            <ul class="feature-list">
              <li>
                <strong>Voice Assistant:</strong> Background microphone access for AI assistant functionality
              </li>
              <li>
                <strong>Persistent Notifications:</strong> Service runs in the background with a notification
              </li>
              <li>
                <strong>Native Performance:</strong> Full access to device capabilities
              </li>
            </ul>
            <p class="mt-2">
              <small class="text-muted">Note: Some features are only available in the native Android app and not in the PWA version.</small>
            </p>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script>
import { defineComponent, ref, computed, onMounted } from 'vue';
import { useStore } from 'vuex';
import { useRouter } from 'vue-router';
import BackgroundAudio from '../plugins/background-audio';
import { Capacitor } from '@capacitor/core';

export default defineComponent({
  name: 'MobileAppDashboard',
  components: {
    
  },
  setup() {
    const store = useStore();
    const router = useRouter();
    
    // Environment info
    const currentEnvironment = computed(() => {
      return process.env.NODE_ENV || 'development';
    });
    
    // Wallet data
    const walletBalance = computed(() => store.getters.getWalletBalance || 0);
    const walletBalanceUsd = computed(() => walletBalance.value * 1.0); // Assuming 1 RDG = $1 USD
    const isWalletConnected = computed(() => {
      return store.getters.isWalletInitialized && store.getters.getWalletAddress;
    });
    
    // Microphone and background service state
    const micPermission = ref('prompt');
    const isServiceRunning = ref(false);
    
    // Check permissions on component mount
    onMounted(async () => {
      if (Capacitor.isNativePlatform()) {
        try {
          const permStatus = await BackgroundAudio.checkPermissions();
          micPermission.value = permStatus.microphone;
          
          const serviceStatus = await BackgroundAudio.isRunning();
          isServiceRunning.value = serviceStatus.running;
        } catch (error) {
          console.error('Error checking permissions:', error);
        }
      }
    });
    
    // Request microphone permission
    const requestMicPermission = async () => {
      if (!Capacitor.isNativePlatform()) {
        alert('Microphone permissions are only available on native platforms');
        return;
      }
      
      try {
        const permStatus = await BackgroundAudio.requestPermissions();
        micPermission.value = permStatus.microphone;
        console.log('Microphone permission status:', micPermission.value);
      } catch (error) {
        console.error('Error requesting microphone permission:', error);
      }
    };
    
    // Start background audio service
    const startBackgroundService = async () => {
      if (!Capacitor.isNativePlatform()) {
        alert('Background service is only available on native platforms');
        return;
      }
      
      if (micPermission.value !== 'granted') {
        alert('Microphone permission is required to start the voice assistant');
        return;
      }
      
      try {
        const result = await BackgroundAudio.start();
        console.log('Background service started:', result);
        isServiceRunning.value = true;
      } catch (error) {
        console.error('Error starting background service:', error);
        alert('Failed to start voice assistant: ' + error.message);
      }
    };
    
    // Stop background audio service
    const stopBackgroundService = async () => {
      if (!Capacitor.isNativePlatform()) {
        alert('Background service is only available on native platforms');
        return;
      }
      
      try {
        const result = await BackgroundAudio.stop();
        console.log('Background service stopped:', result);
        isServiceRunning.value = false;
      } catch (error) {
        console.error('Error stopping background service:', error);
        alert('Failed to stop voice assistant: ' + error.message);
      }
    };
    
    // Action handlers
    const handleSend = () => {
      console.log('Send button clicked');
      // Implementation would go here
    };
    
    const handleReceive = () => {
      console.log('Receive button clicked');
      // Implementation would go here
    };
    
    const handleTrade = () => {
      console.log('Trade button clicked');
      // Implementation would go here
    };
    
    // Development controls
    const toggleDevMode = () => {
      console.log('Toggling development mode');
      // This would toggle the development mode in a real implementation
      // For now, it's just a placeholder
    };
    
    const goToExplorer = () => {
      // Navigate to the explorer view (the original dashboard)
      router.push('/');
    };
    
    const goToWallet = () => {
      // Navigate to the wallet app
      router.push('/app');
    };
    
    // Format balance for display
    const formatBalance = (balance) => {
      if (typeof balance !== 'number') {
        return '0.00';
      }
      return balance.toFixed(2);
    };
    
    return {
      currentEnvironment,
      walletBalance,
      walletBalanceUsd,
      isWalletConnected,
      micPermission,
      isServiceRunning,
      requestMicPermission,
      startBackgroundService,
      stopBackgroundService,
      handleSend,
      handleReceive,
      handleTrade,
      toggleDevMode,
      goToExplorer,
      goToWallet,
      formatBalance
    };
  }
});
</script>

<style scoped>
#mobile-app-dashboard {
  font-family: Avenir, Helvetica, Arial, sans-serif;
  -webkit-font-smoothing: antialiased;
  -moz-osx-font-smoothing: grayscale;
  flex-grow: 1;
  background-color: #000;
  color: #fff;
  min-height: 100vh;
}

.header-container {
  margin: 0;
  padding: 0;
  line-height: 0;
}

.content-container {
  padding: 0 1rem;
}

.info-section, .balance-section, .dev-controls, .pwa-info, .mic-permission-section {
  background-color: rgba(0, 0, 0, 0.2);
}

.info-item {
  margin-bottom: 0.5rem;
}

.wallet-balance {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 1rem;
}

.balance-amount {
  font-size: 1.2rem;
  font-weight: bold;
}

.wallet-not-connected {
  color: #aaa;
  font-style: italic;
  margin-bottom: 1rem;
}

.action-buttons {
  display: flex;
  flex-direction: column;
}

.btn-primary {
  background-color: #8b6914;
  border-color: #7a5c11;
}

.btn-primary:hover {
  background-color: #7a5c11;
  border-color: #69500e;
}

.btn-outline-light {
  border-color: #444;
  color: #fff;
}

.btn-outline-light:hover {
  background-color: #333;
  color: #fff;
  border-color: #555;
}

/* Microphone permission section styles */
.mic-permission-section {
  margin-bottom: 1rem;
}

.permission-status, .service-status {
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.text-success {
  color: #28a745 !important;
}

.text-warning {
  color: #ffc107 !important;
}

.text-danger {
  color: #dc3545 !important;
}

.feature-list {
  padding-left: 1.5rem;
  margin-top: 0.5rem;
}

.feature-list li {
  margin-bottom: 0.5rem;
}
</style>