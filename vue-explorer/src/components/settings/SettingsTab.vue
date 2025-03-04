<template>
  <div>
    <div class="d-flex align-items-center dashboard-header">
      <h3 class="mb-0 ms-3">Settings</h3>
    </div>

    <!-- Main Settings Section -->
    <div class="card text-white mb-4" style="background-color: #121212;">
      <div class="card-body">
        <!-- Navigation Tabs (Horizontal) -->
        <div class="nav nav-tabs nav-pills mb-3" role="tablist">
          <button 
            class="nav-link" 
            :class="{ active: activeTab === 'general' }"
            @click="activeTab = 'general'"
          >
            General
          </button>
          <button 
            class="nav-link" 
            :class="{ active: activeTab === 'keys' }"
            @click="activeTab = 'keys'"
          >
            API Keys
          </button>
          <button 
            class="nav-link" 
            :class="{ active: activeTab === 'mnemonics' }"
            @click="activeTab = 'mnemonics'"
          >
            Mnemonics
          </button>
          <button 
            class="nav-link" 
            :class="{ active: activeTab === 'addresses' }"
            @click="activeTab = 'addresses'"
          >
            Addresses
          </button>
          <button 
            class="nav-link" 
            :class="{ active: activeTab === 'contacts' }"
            @click="activeTab = 'contacts'"
          >
            Contacts
          </button>
          <button 
            class="nav-link" 
            :class="{ active: activeTab === 'email' }"
            @click="activeTab = 'email'"
          >
            Email
          </button>
          <button 
            class="nav-link" 
            :class="{ active: activeTab === 'deployment' }"
            @click="activeTab = 'deployment'"
          >
            Deployment
          </button>
        </div>
        
        <div class="row">

          <!-- Tab Content -->
          <div class="col-md-12">
            <div class="tab-content">
              <!-- General Settings -->
              <div v-if="activeTab === 'general'" class="tab-pane fade show active">
                <GeneralTab 
                  :addresses-count="savedAddresses.length"
                  :mnemonics-count="mnemonics.length"
                  :contacts-count="contacts.length"
                  :servers-count="deploymentServers.length"
                  :config-data="configData"
                  @show-import-modal="showImportModal = true"
                  @show-export-modal="showExportModal = true"
                />
              </div>
              
              <!-- Keys Settings -->
              <div v-if="activeTab === 'keys'" class="tab-pane fade show active">
                <KeysTab 
                  :keys="keys"
                  :ai-keys="aiKeys"
                  @update:keys="keys = $event"
                  @update:aiKeys="aiKeys = $event"
                />
              </div>
              
              <!-- Mnemonics Settings -->
              <div v-if="activeTab === 'mnemonics'" class="tab-pane fade show active">
                <MnemonicsTab 
                  :mnemonics="mnemonics"
                  @show-add-mnemonic-modal="showAddMnemonicModal = true"
                  @remove-mnemonic="removeMnemonic"
                />
              </div>
              
              <!-- Email Settings -->
              <div v-if="activeTab === 'email'" class="tab-pane fade show active">
                <EmailTab 
                  :email="email"
                  @update:email="email = $event"
                />
              </div>

              <!-- Addresses Settings -->
              <div v-if="activeTab === 'addresses'" class="tab-pane fade show active">
                <AddressesTab 
                  :saved-addresses="savedAddresses"
                  @show-add-address-modal="showAddAddressModal = true"
                  @remove-address="removeAddress"
                />
              </div>

              <!-- Contacts Settings -->
              <div v-if="activeTab === 'contacts'" class="tab-pane fade show active">
                <ContactsTab 
                  :contacts="contacts"
                  @show-add-contact-modal="showAddContactModal = true"
                  @remove-contact="removeContact"
                />
              </div>

              <!-- Deployment Servers Settings -->
              <div v-if="activeTab === 'deployment'" class="tab-pane fade show active">
                <DeploymentTab 
                  :deployment-servers="deploymentServers"
                  @show-add-server-modal="showAddServerModal = true"
                  @remove-server="removeServer"
                />
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- Modals -->
    <AddAddressModal 
      :show="showAddAddressModal"
      @close="showAddAddressModal = false"
      @add="addAddress"
    />
    
    <AddMnemonicModal 
      :show="showAddMnemonicModal"
      @close="showAddMnemonicModal = false"
      @add="addMnemonic"
    />
    
    <AddContactModal 
      :show="showAddContactModal"
      @close="showAddContactModal = false"
      @add="addContact"
    />
    
    <AddServerModal 
      :show="showAddServerModal"
      @close="showAddServerModal = false"
      @add="addServer"
    />
    
    <ImportModal 
      :show="showImportModal"
      @close="showImportModal = false"
      @import="importConfig"
    />
    
    <ExportModal 
      :show="showExportModal"
      :config-data="configData"
      @close="showExportModal = false"
    />
  </div>
</template>

<script>
import { defineComponent, ref, computed, onMounted, watch } from 'vue';
import { useStore } from 'vuex';

// Import tab components
import GeneralTab from './tabs/GeneralTab.vue';
import KeysTab from './tabs/KeysTab.vue';
import MnemonicsTab from './tabs/MnemonicsTab.vue';
import AddressesTab from './tabs/AddressesTab.vue';
import ContactsTab from './tabs/ContactsTab.vue';
import EmailTab from './tabs/EmailTab.vue';
import DeploymentTab from './tabs/DeploymentTab.vue';

// Import modal components
import AddAddressModal from './modals/AddAddressModal.vue';
import AddMnemonicModal from './modals/AddMnemonicModal.vue';
import AddContactModal from './modals/AddContactModal.vue';
import AddServerModal from './modals/AddServerModal.vue';
import ImportModal from './modals/ImportModal.vue';
import ExportModal from './modals/ExportModal.vue';

export default defineComponent({
  name: 'SettingsTab',
  components: {
    GeneralTab,
    KeysTab,
    MnemonicsTab,
    AddressesTab,
    ContactsTab,
    EmailTab,
    DeploymentTab,
    AddAddressModal,
    AddMnemonicModal,
    AddContactModal,
    AddServerModal,
    ImportModal,
    ExportModal
  },
  setup() {
    const store = useStore();
    
    // Active tab state
    const activeTab = ref('general');
    
    // Config data from store
    const configData = computed(() => store.getters.getConfigData || {});
    
    // Keys state
    const keys = ref({
      etherscan: '',
      recaptcha: '',
      aws_access: '',
      aws_secret: ''
    });
    
    // AI Keys state
    const aiKeys = ref({
      anthropic: '',
      openai: '',
      gemini: '',
      elevenlabs: ''
    });
    
    // Email settings state
    const email = ref({
      from: '',
      to: ''
    });
    
    // Saved addresses state
    const savedAddresses = ref([]);
    const showAddAddressModal = ref(false);
    const newAddress = ref({
      name: '',
      address: '',
      contact: ''
    });
    
    // Mnemonics state
    const mnemonics = ref([]);
    const showAddMnemonicModal = ref(false);
    const newMnemonic = ref({
      name: '',
      mnemonic: '',
      passphrase: '',
      persist_disk: true
    });
    
    // Contacts state
    const contacts = ref([]);
    const showAddContactModal = ref(false);
    const newContact = ref({
      name: '',
      peer_id: ''
    });
    
    // Deployment servers state
    const deploymentServers = ref([]);
    const showAddServerModal = ref(false);
    const newServer = ref({
      ssh_host: '',
      ssh_user: '',
      external_ipv4: '',
      external_hostname: '',
      deploy_metrics_instance: false,
      is_localhost: false,
      instances: []
    });
    
    // Import/Export state
    const showImportModal = ref(false);
    const showExportModal = ref(false);
    const importConfigText = ref('');
    const exportConfigText = ref('');
    const exportFormat = ref('json');
    const includeSecrets = ref(false);
    const overwriteMode = ref(false);
    const importResult = ref(null);
    
    // Initialize data from store
    const initializeFromConfig = () => {
      const config = configData.value;
      
      // Check if config is an error object
      if (config && typeof config === 'object' && config.message !== undefined) {
        console.error('Config data is an error object:', config);
        return; // Don't initialize from an error object
      }
      
      // Initialize keys
      if (config.keys) {
        keys.value = {
          etherscan: config.keys.etherscan || '',
          recaptcha: config.keys.recaptcha || '',
          aws_access: config.keys.aws_access || '',
          aws_secret: config.keys.aws_secret || ''
        };
        
        // Initialize AI keys
        if (config.keys.ai) {
          aiKeys.value = {
            anthropic: config.keys.ai.anthropic || '',
            openai: config.keys.ai.openai || '',
            gemini: config.keys.ai.gemini || '',
            elevenlabs: config.keys.ai.elevenlabs || ''
          };
        }
      }
      
      // Initialize email settings
      if (config.email) {
        email.value = {
          from: config.email.from || '',
          to: config.email.to || ''
        };
      }
      
      // Initialize saved addresses
      if (config.local && config.local.saved_addresses) {
        savedAddresses.value = [...config.local.saved_addresses];
      }
      
      // Initialize mnemonics
      if (config.local && config.local.mnemonics) {
        mnemonics.value = [...config.local.mnemonics];
      }
      
      // Initialize contacts
      if (config.local && config.local.contacts) {
        contacts.value = [...config.local.contacts];
      }
      
      // Initialize deployment servers
      if (config.local && config.local.deploy && config.local.deploy.servers) {
        deploymentServers.value = [...config.local.deploy.servers];
      }
    };
    
    // Save config to store
    const saveConfig = () => {
      const newConfig = { ...configData.value };
      
      // Ensure necessary objects exist
      if (!newConfig.keys) newConfig.keys = {};
      if (!newConfig.keys.ai) newConfig.keys.ai = {};
      if (!newConfig.email) newConfig.email = {};
      if (!newConfig.local) newConfig.local = {};
      if (!newConfig.local.deploy) newConfig.local.deploy = {};
      
      // Update keys
      newConfig.keys.etherscan = keys.value.etherscan;
      newConfig.keys.recaptcha = keys.value.recaptcha;
      newConfig.keys.aws_access = keys.value.aws_access;
      newConfig.keys.aws_secret = keys.value.aws_secret;
      
      // Update AI keys
      newConfig.keys.ai = {
        anthropic: aiKeys.value.anthropic,
        openai: aiKeys.value.openai,
        gemini: aiKeys.value.gemini,
        elevenlabs: aiKeys.value.elevenlabs
      };
      
      // Update email settings
      newConfig.email = {
        from: email.value.from,
        to: email.value.to
      };
      
      // Update saved addresses
      newConfig.local.saved_addresses = [...savedAddresses.value];
      
      // Update mnemonics
      newConfig.local.mnemonics = [...mnemonics.value];
      
      // Update contacts
      newConfig.local.contacts = [...contacts.value];
      
      // Update deployment servers
      if (!newConfig.local.deploy) newConfig.local.deploy = {};
      newConfig.local.deploy.servers = [...deploymentServers.value];
      
      // Save to store
      store.commit('setConfigData', newConfig);
    };
    
    // Watch for changes and save to store
    watch([keys, aiKeys, email, savedAddresses, mnemonics, contacts, deploymentServers], () => {
      saveConfig();
    }, { deep: true });
    
    // Address methods
    const addAddress = () => {
      if (newAddress.value.address) {
        savedAddresses.value.push({
          name: newAddress.value.name,
          address: newAddress.value.address,
          contact: newAddress.value.contact
        });
        
        // Reset form
        newAddress.value = {
          name: '',
          address: '',
          contact: ''
        };
        
        // Close modal
        showAddAddressModal.value = false;
        
        // Save config
        saveConfig();
      }
    };
    
    const removeAddress = (index) => {
      savedAddresses.value.splice(index, 1);
      saveConfig();
    };
    
    // Mnemonic methods
    const addMnemonic = () => {
      if (newMnemonic.value.name && newMnemonic.value.mnemonic) {
        mnemonics.value.push({
          name: newMnemonic.value.name,
          mnemonic: newMnemonic.value.mnemonic,
          passphrase: newMnemonic.value.passphrase,
          persist_disk: newMnemonic.value.persist_disk
        });
        
        // Reset form
        newMnemonic.value = {
          name: '',
          mnemonic: '',
          passphrase: '',
          persist_disk: true
        };
        
        // Close modal
        showAddMnemonicModal.value = false;
        
        // Save config
        saveConfig();
      }
    };
    
    const removeMnemonic = (index) => {
      mnemonics.value.splice(index, 1);
      saveConfig();
    };
    
    // Contact methods
    const addContact = () => {
      if (newContact.value.name) {
        contacts.value.push({
          name: newContact.value.name,
          peer_id: newContact.value.peer_id
        });
        
        // Reset form
        newContact.value = {
          name: '',
          peer_id: ''
        };
        
        // Close modal
        showAddContactModal.value = false;
        
        // Save config
        saveConfig();
      }
    };
    
    const removeContact = (index) => {
      contacts.value.splice(index, 1);
      saveConfig();
    };
    
    // Server methods
    const addServer = () => {
      if (newServer.value.ssh_host && newServer.value.ssh_user && newServer.value.external_ipv4) {
        deploymentServers.value.push({
          ssh_host: newServer.value.ssh_host,
          ssh_user: newServer.value.ssh_user,
          external_ipv4: newServer.value.external_ipv4,
          external_hostname: newServer.value.external_hostname,
          deploy_metrics_instance: newServer.value.deploy_metrics_instance,
          is_localhost: newServer.value.is_localhost,
          instances: []
        });
        
        // Reset form
        newServer.value = {
          ssh_host: '',
          ssh_user: '',
          external_ipv4: '',
          external_hostname: '',
          deploy_metrics_instance: false,
          is_localhost: false,
          instances: []
        };
        
        // Close modal
        showAddServerModal.value = false;
        
        // Save config
        saveConfig();
      }
    };
    
    const removeServer = (index) => {
      deploymentServers.value.splice(index, 1);
      saveConfig();
    };
    
    // Import/Export methods
    const validateImportConfig = () => {
      try {
        if (!importConfigText.value.trim()) {
          importResult.value = null;
          return;
        }
        
        // Use the WASM binding to parse and validate the config
        const result = store.state.wasm.parse_config_data(importConfigText.value);
        
        // Check if the result is an error (ErrorInfo)
        if (result && result.code !== undefined) {
          // This is an ErrorInfo object
          importResult.value = {
            success: false,
            message: `Invalid configuration: ${result.description || result.message || 'Unknown error'}`,
            error: result.description_extended || result.message || 'Validation failed'
          };
        } else {
          // Valid config
          importResult.value = {
            success: true,
            message: 'Valid configuration',
            data: JSON.parse(result)
          };
        }
      } catch (error) {
        importResult.value = {
          success: false,
          message: `Error validating configuration: ${error.message}`,
          error: error.message
        };
      }
    };
    
    const importConfig = (importData) => {
      try {
        // Get the imported config and overwrite mode flag
        const importedConfig = importData.config;
        const shouldOverwrite = importData.overwrite;
        
        // Create a variable to hold the final config
        let finalConfig;
        
        if (shouldOverwrite) {
          // Complete overwrite - use the imported config directly
          finalConfig = { ...importedConfig };
          
          // Save to store
          store.commit('setConfigData', finalConfig);
        } else {
          // Merge mode - use the WASM binding to merge configs
          // Note: The order is reversed from the previous implementation
          // The imported config is now the base, and the current config is merged into it
          
          // Get the current config
          const currentConfig = { ...configData.value };
          
          // Use the WASM binding to merge configs
          // Note: In the WASM function, the newly imported config should be the base
          // and the previous config should be the second argument
          const mergedConfigStr = store.state.wasm.merge_config_data(
            JSON.stringify(importedConfig),
            JSON.stringify(currentConfig)
          );
          
          // Check if the result is an error (ErrorInfo)
          if (mergedConfigStr && typeof mergedConfigStr === 'object' && mergedConfigStr.code !== undefined) {
            // This is an ErrorInfo object
            throw new Error(`Failed to merge configs: ${mergedConfigStr.description || mergedConfigStr.message || 'Unknown error'}`);
          }
          
          // Parse the merged config
          const parsedConfig = JSON.parse(mergedConfigStr);
          
          // Check if the parsed config is an error object
          if (parsedConfig && typeof parsedConfig === 'object' && parsedConfig.message !== undefined) {
            throw new Error(`Invalid configuration: ${parsedConfig.description || parsedConfig.message || 'Unknown error'}`);
          }
          
          finalConfig = parsedConfig;
          
          // Save merged config to store
          store.commit('setConfigData', finalConfig);
        }
        
        // Save directly to localStorage to ensure it's stored
        localStorage.setItem('configData', JSON.stringify(finalConfig));
        
        // Reinitialize from updated config
        initializeFromConfig();
        
        // Force refresh of metrics data
        store.dispatch('refreshMetrics');
        
        // Close modal
        showImportModal.value = false;
      } catch (error) {
        alert(`Error importing configuration: ${error.message}`);
      }
    };
    
    const updateExportText = () => {
      try {
        const config = configData.value;
        
        // Check if config is an error object
        if (config && typeof config === 'object' && config.message !== undefined) {
          console.error('Config data is an error object:', config);
          exportConfigText.value = `Error: Invalid configuration data (${config.message || 'Unknown error'})`;
          return;
        }
        
        const configToExport = { ...config };
        
        // Remove sensitive information if not including secrets
        if (!includeSecrets.value) {
          if (configToExport.keys) {
            if (configToExport.keys.ai) {
              configToExport.keys.ai = {
                anthropic: configToExport.keys.ai.anthropic ? '***' : '',
                openai: configToExport.keys.ai.openai ? '***' : '',
                gemini: configToExport.keys.ai.gemini ? '***' : '',
                elevenlabs: configToExport.keys.ai.elevenlabs ? '***' : ''
              };
            }
            
            configToExport.keys = {
              ...configToExport.keys,
              etherscan: configToExport.keys.etherscan ? '***' : '',
              recaptcha: configToExport.keys.recaptcha ? '***' : '',
              aws_access: configToExport.keys.aws_access ? '***' : '',
              aws_secret: configToExport.keys.aws_secret ? '***' : ''
            };
          }
          
          // Remove mnemonics
          if (configToExport.local && configToExport.local.mnemonics) {
            configToExport.local.mnemonics = configToExport.local.mnemonics.map(m => ({
              ...m,
              mnemonic: '***',
              passphrase: m.passphrase ? '***' : ''
            }));
          }
        }
        
        // Format based on selected format
        if (exportFormat.value === 'json') {
          exportConfigText.value = JSON.stringify(configToExport, null, 2);
        } else {
          // Use the WASM binding to convert to TOML
          const configJson = JSON.stringify(configToExport);
          const tomlResult = store.state.wasm.export_config_to_toml(configJson);
          
          // Check if the result is an error (ErrorInfo)
          if (tomlResult && typeof tomlResult === 'object' && tomlResult.code !== undefined) {
            // This is an ErrorInfo object
            throw new Error(`Failed to convert to TOML: ${tomlResult.description || tomlResult.message || 'Unknown error'}`);
          }
          
          exportConfigText.value = tomlResult;
        }
      } catch (error) {
        exportConfigText.value = `Error generating export: ${error.message}`;
      }
    };
    
    const copyToClipboard = () => {
      try {
        navigator.clipboard.writeText(exportConfigText.value);
        alert('Configuration copied to clipboard');
      } catch (error) {
        alert(`Error copying to clipboard: ${error.message}`);
      }
    };
    
    const downloadConfig = () => {
      try {
        const blob = new Blob([exportConfigText.value], { type: 'text/plain' });
        const url = URL.createObjectURL(blob);
        const a = document.createElement('a');
        a.href = url;
        a.download = `config.${exportFormat.value}`;
        document.body.appendChild(a);
        a.click();
        document.body.removeChild(a);
        URL.revokeObjectURL(url);
      } catch (error) {
        alert(`Error downloading configuration: ${error.message}`);
      }
    };
    
    const toggleOverwriteMode = () => {
      overwriteMode.value = !overwriteMode.value;
    };
    
    // Initialize on mount
    onMounted(() => {
      initializeFromConfig();
      
      // Set up export text
      updateExportText();
    });
    
    // Watch for changes to export format or include secrets
    watch([exportFormat, includeSecrets], () => {
      updateExportText();
    });
    
    return {
      // State
      activeTab,
      keys,
      aiKeys,
      email,
      savedAddresses,
      mnemonics,
      contacts,
      deploymentServers,
      
      // Modal state
      showAddAddressModal,
      showAddMnemonicModal,
      showAddContactModal,
      showAddServerModal,
      showImportModal,
      showExportModal,
      
      // Form state
      newAddress,
      newMnemonic,
      newContact,
      newServer,
      
      // Import/Export state
      importConfigText,
      exportConfigText,
      exportFormat,
      includeSecrets,
      overwriteMode,
      importResult,
      
      // Methods
      addAddress,
      removeAddress,
      addMnemonic,
      removeMnemonic,
      addContact,
      removeContact,
      addServer,
      removeServer,
      validateImportConfig,
      importConfig,
      updateExportText,
      copyToClipboard,
      downloadConfig,
      toggleOverwriteMode
    };
  }
});
</script>

<style scoped>
.dashboard-header {
  margin-bottom: 1.5rem;
}

.nav-tabs {
  border-bottom: 1px solid #343a40;
}

.nav-tabs .nav-link {
  color: #adb5bd;
  border: none;
  border-bottom: 2px solid transparent;
  border-radius: 0;
  padding: 0.5rem 1rem;
  margin-right: 0.5rem;
}

.nav-tabs .nav-link:hover {
  color: #fff;
  border-bottom-color: #6c757d;
}

.nav-tabs .nav-link.active {
  color: #fff;
  background-color: transparent;
  border-bottom-color: #ffc107;
}

.tab-pane {
  padding: 1.5rem 0;
}

.form-control {
  border: 1px solid #343a40;
}

.form-control:focus {
  border-color: #ffc107;
  box-shadow: 0 0 0 0.2rem rgba(255, 193, 7, 0.25);
}

.modal {
  background-color: rgba(0, 0, 0, 0.5);
}

.modal-content {
  border: 1px solid #343a40;
}

.btn-gold {
  background-color: #ffc107;
  color: #212529;
  border: none;
}

.btn-gold:hover {
  background-color: #e0a800;
  color: #212529;
}

.import-button, .export-button {
  background-color: #343a40;
  color: #fff;
  border: 1px solid #6c757d;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 0.5rem;
}

.import-button:hover, .export-button:hover {
  background-color: #495057;
  color: #fff;
}

.button-icon {
  margin-left: 0.5rem;
}

.status-indicator {
  padding: 0.25rem 0.5rem;
  border-radius: 0.25rem;
  font-weight: 500;
}

.status-success {
  color: #28a745;
}

.status-error {
  color: #dc3545;
}

.status-neutral {
  color: #6c757d;
}

.validation-status {
  padding: 0.5rem;
  border-radius: 0.25rem;
}

.address-value {
  word-break: break-all;
}

.mnemonic-item, .address-item, .contact-item, .server-item {
  background-color: #1e1e1e;
  transition: background-color 0.2s;
}

.mnemonic-item:hover, .address-item:hover, .contact-item:hover, .server-item:hover {
  background-color: #2c2c2c;
}
</style>
