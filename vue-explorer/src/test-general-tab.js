// Simple test script to verify GeneralTab component works without recursive update error
import { createApp } from 'vue';
import { createStore } from 'vuex';
import GeneralTab from './components/settings/tabs/GeneralTab.vue';

// Create a simple store with configData
const store = createStore({
  state: {
    configData: {
      local: {
        saved_addresses: [],
        mnemonics: [],
        contacts: [],
        deploy: {
          servers: []
        },
        xpubs: ['xpub1', 'xpub2'] // Test data
      },
      keys: {
        etherscan: 'test',
        recaptcha: 'test',
        aws_access: 'test',
        aws_secret: 'test',
        ai: {
          anthropic: 'test',
          openai: 'test',
          gemini: 'test',
          elevenlabs: 'test'
        }
      }
    }
  },
  getters: {
    getConfigData: (state) => state.configData
  }
});

// Create a simple app that renders the GeneralTab component
const app = createApp({
  template: `
    <div>
      <h1>GeneralTab Test</h1>
      <general-tab 
        :addresses-count="3"
        :mnemonics-count="2"
        :contacts-count="5"
        :servers-count="1"
        :config-data="$store.getters.getConfigData"
      />
    </div>
  `,
  components: {
    GeneralTab
  }
});

// Use the store
app.use(store);

// Mount the app
app.mount('#app');

console.log('Test script loaded successfully');
