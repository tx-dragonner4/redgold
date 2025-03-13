<template>
  <div class="send-modal" v-if="show">
    <div class="modal-backdrop" @click="close"></div>
    <div class="modal-content">
      <div class="modal-header py-2">
        <div class="d-flex align-items-center w-100">
          <h4 class="modal-title mb-0 me-4">Send</h4>
          <!-- Transaction Stage Indicator -->
          <div class="transaction-stages flex-grow-1">
            <div class="stage-container">
              <div 
                v-for="(stage, index) in stages" 
                :key="stage.id"
                class="stage"
                :class="{ 
                  'active': currentStage >= index, 
                  'completed': currentStage > index 
                }"
              >
                <div class="stage-number">{{ index + 1 }}</div>
                <div class="stage-label">{{ stage.label }}</div>
                <div class="stage-connector" v-if="index < stages.length - 1"></div>
              </div>
            </div>
          </div>
        </div>
        <button type="button" class="btn-close" @click="close" aria-label="Close"></button>
      </div>
      
      <div class="modal-body">
        
        <!-- Stage 1: Prepare Transaction -->
        <div v-if="currentStage === 0" class="transaction-form">

                    
          <!-- Destination -->
          <div class="form-group mb-3">
            <div class="d-flex justify-content-between align-items-center mb-2">
              <label class="form-label field-label">Destination</label>
              <div class="address-mode-toggle">
                <button 
                  class="toggle-btn" 
                  :class="{ 'active': !useSavedAddress }"
                  @click="useSavedAddress = false"
                >
                  Raw
                </button>
                <button 
                  class="toggle-btn" 
                  :class="{ 'active': useSavedAddress }"
                  @click="useSavedAddress = true"
                >
                  Saved
                </button>
              </div>
            </div>
            
            <!-- Raw Address Input -->
            <div v-if="!useSavedAddress">
              <div class="input-group mb-2">
                <input 
                  type="text" 
                  class="form-control" 
                  v-model="recipientAddress" 
                  placeholder="Enter address here"
                  :class="{ 'is-invalid': errors.recipientAddress }"
                />
              </div>
              <small class="form-text text-danger" v-if="errors.recipientAddress">
                {{ errors.recipientAddress }}
              </small>
              
              <!-- Save Address Button -->
              <button 
                class="btn btn-outline-secondary btn-sm mt-2 mb-2" 
                @click="saveAddress = !saveAddress"
                v-if="!isAddressFromSaved && recipientAddress"
              >
                Save to new address
              </button>
              
              <!-- Address Name Input (if saving) -->
              <div class="mb-2" v-if="saveAddress">
                <input 
                  type="text" 
                  class="form-control" 
                  v-model="newAddressName" 
                  placeholder="Enter a name for this address"
                />
                <small class="form-text text-danger" v-if="errors.newAddressName">
                  {{ errors.newAddressName }}
                </small>
              </div>
            </div>
            
            <!-- Saved Addresses Dropdown -->
            <div v-else>
              <select 
                class="form-select" 
                v-model="selectedSavedAddressId"
                @change="onSavedAddressChange"
              >
                <option value="" disabled selected>Select a saved address</option>
                <option 
                  v-for="address in savedAddresses" 
                  :key="address.id" 
                  :value="address.id"
                >
                  {{ address.name }} - {{ truncateAddress(address.address) }}
                </option>
              </select>
            </div>
          </div>
          
          <!-- Currency Denomination Toggle -->
          <div class="form-group mb-3">
            <label class="form-label field-label">Denomination</label>
            <div class="btn-group w-100">
              <button 
                class="btn" 
                :class="currentDenomination === 'USD' ? 'btn-primary' : 'btn-outline-primary'"
                @click="currentDenomination = 'USD'"
              >
                USD
              </button>
              <button 
                class="btn" 
                :class="currentDenomination === 'RDG' ? 'btn-primary' : 'btn-outline-primary'"
                @click="currentDenomination = 'RDG'"
              >
                RDG
              </button>
            </div>
          </div>
          
          <!-- Amount Input -->
          <div class="form-group mb-3">
            <label class="form-label field-label">Amount</label>
            <div class="input-group">
              <span class="input-group-text" v-if="currentDenomination === 'USD'">$</span>
              <input 
                type="number" 
                class="form-control" 
                v-model="amount" 
                placeholder="0.00"
                step="0.01"
                min="0"
              />
              <span class="input-group-text" v-if="currentDenomination === 'RDG'">RDG</span>
            </div>
            <small class="form-text text-muted" v-if="currentDenomination === 'USD'">
              ≈ {{ usdToRdg(amount) }} RDG
            </small>
            <small class="form-text text-muted" v-else>
              ≈ ${{ rdgToUsd(amount) }} USD
            </small>
            <small class="form-text text-danger" v-if="errors.amount">
              {{ errors.amount }}
            </small>
          </div>

          <!-- Transaction Fee -->
          <div class="form-group mb-3">
            <label class="form-label field-label">Transaction Fee</label>
            <div class="fee-options mb-2">
              <button 
                v-for="(fee, key) in feePresets" 
                :key="key"
                class="btn btn-sm me-2"
                :class="selectedFeePreset === key ? 'btn-primary' : 'btn-outline-primary'"
                @click="selectFeePreset(key)"
              >
                {{ key.charAt(0).toUpperCase() + key.slice(1) }} ({{ fee }} RDG)
              </button>
              <button 
                class="btn btn-sm"
                :class="selectedFeePreset === 'custom' ? 'btn-primary' : 'btn-outline-primary'"
                @click="selectedFeePreset = 'custom'"
              >
                Custom
              </button>
            </div>
            
            <!-- Custom Fee Input -->
            <div class="input-group" v-if="selectedFeePreset === 'custom'">
              <input 
                type="number" 
                class="form-control" 
                v-model="customFee" 
                placeholder="0.00"
                step="0.001"
                min="0"
              />
              <span class="input-group-text">RDG</span>
            </div>
            <small class="form-text text-muted">
              Estimated confirmation time: {{ getConfirmationTime() }}
            </small>
          </div>
          
          <!-- Balance Information -->
          <div class="balance-info alert alert-info mb-3">
            <div class="d-flex justify-content-between">
              <span>Available Balance:</span>
              <span>{{ formatBalance(availableBalance) }} RDG</span>
            </div>
            <div class="d-flex justify-content-between">
              <span>Amount + Fee:</span>
              <span>{{ formatBalance(parseFloat(amount) + getCurrentFee()) }} RDG</span>
            </div>
            <div class="d-flex justify-content-between fw-bold">
              <span>Remaining Balance:</span>
              <span>{{ formatBalance(availableBalance - parseFloat(amount) - getCurrentFee()) }} RDG</span>
            </div>
          </div>
          
          <!-- Error Message -->
          <div class="alert alert-danger" v-if="generalError">
            {{ generalError }}
          </div>
        </div>
        
        <!-- Stage 2: Review & Sign -->
        <div v-if="currentStage === 1" class="transaction-review">
          <div class="alert alert-info mb-4">
            Please review your transaction details before signing.
          </div>
          
          <div class="transaction-details">
            <div class="detail-row">
              <div class="detail-label">Recipient:</div>
              <div class="detail-value">{{ truncateAddress(recipientAddress) }}</div>
            </div>
            <div class="detail-row">
              <div class="detail-label">Amount:</div>
              <div class="detail-value">{{ amount }} RDG</div>
            </div>
            <div class="detail-row">
              <div class="detail-label">Fee:</div>
              <div class="detail-value">{{ getCurrentFee() }} RDG</div>
            </div>
            <div class="detail-row">
              <div class="detail-label">Total:</div>
              <div class="detail-value">{{ parseFloat(amount) + getCurrentFee() }} RDG</div>
            </div>
            <div class="detail-row">
              <div class="detail-label">Remaining Balance:</div>
              <div class="detail-value">{{ formatBalance(availableBalance - parseFloat(amount) - getCurrentFee()) }} RDG</div>
            </div>
          </div>
          
          <!-- Transaction Hash Preview -->
          <div class="transaction-hash mt-3 mb-3">
            <div class="form-label">Transaction Hash:</div>
            <div class="hash-preview p-2 bg-dark text-light rounded">
              {{ transactionHash || 'Transaction not yet signed' }}
            </div>
          </div>
          
          <!-- Error Message -->
          <div class="alert alert-danger" v-if="generalError">
            {{ generalError }}
          </div>
        </div>
        
        <!-- Stage 3: Broadcast & Confirm -->
        <div v-if="currentStage === 2" class="transaction-confirm">
          <div v-if="transactionStatus === 'pending'" class="text-center">
            <div class="spinner-border text-primary mb-3" role="status">
              <span class="visually-hidden">Loading...</span>
            </div>
            <p>Broadcasting transaction to the network...</p>
          </div>
          
          <div v-else-if="transactionStatus === 'success'" class="text-center">
            <div class="success-icon mb-3">
              <i class="bi bi-check-circle-fill text-success" style="font-size: 3rem;"></i>
            </div>
            <h5 class="mb-3">Transaction Submitted Successfully!</h5>
            <p>Your transaction has been submitted to the network and is awaiting confirmation.</p>
            
            <div class="transaction-hash mt-3 mb-3">
              <div class="form-label">Transaction Hash:</div>
              <div class="hash-preview p-2 bg-dark text-light rounded d-flex justify-content-between">
                <span>{{ transactionHash }}</span>
                <button class="btn btn-sm btn-outline-light" @click="copyHash">
                  <i class="bi bi-clipboard"></i>
                </button>
              </div>
            </div>
            
            <p class="text-muted">
              The transaction will be confirmed in approximately {{ getConfirmationTime() }}.
            </p>
          </div>
          
          <div v-else-if="transactionStatus === 'error'" class="text-center">
            <div class="error-icon mb-3">
              <i class="bi bi-x-circle-fill text-danger" style="font-size: 3rem;"></i>
            </div>
            <h5 class="mb-3">Transaction Failed</h5>
            <p>There was an error broadcasting your transaction:</p>
            <div class="alert alert-danger">
              {{ generalError }}
            </div>
          </div>
        </div>
      </div>
      
      <div class="modal-footer">
        <!-- Stage 1 Buttons -->
        <div v-if="currentStage === 0">
          <button type="button" class="btn btn-secondary me-2" @click="close">Cancel</button>
          <button 
            type="button" 
            class="btn btn-primary" 
            @click="prepareTransaction"
            :disabled="!isFormValid"
          >
            Continue
          </button>
        </div>
        
        <!-- Stage 2 Buttons -->
        <div v-if="currentStage === 1">
          <button type="button" class="btn btn-secondary me-2" @click="currentStage = 0">Back</button>
          <button type="button" class="btn btn-primary" @click="signTransaction">Sign Transaction</button>
        </div>
        
        <!-- Stage 3 Buttons -->
        <div v-if="currentStage === 2">
          <button 
            type="button" 
            class="btn btn-secondary me-2" 
            @click="close"
            v-if="transactionStatus !== 'pending'"
          >
            Close
          </button>
          <button 
            type="button" 
            class="btn btn-primary" 
            @click="viewTransaction"
            v-if="transactionStatus === 'success'"
          >
            View Transaction
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

<script>
import { defineComponent, ref, computed, watch, onMounted } from 'vue';
import { useStore } from 'vuex';
import { 
  validateAddress, 
  prepareTransaction, 
  signTransaction, 
  broadcastTransaction,
  getTransactionFeePresets,
  estimateConfirmationTime,
  formatAddress,
  usdToRdg,
  rdgToUsd
} from '../../../utils/transaction-utils.js';

export default defineComponent({
  name: 'SendModal',
  props: {
    show: {
      type: Boolean,
      default: false
    }
  },
  emits: ['close', 'transaction-complete'],
  setup(props, { emit }) {
    // Transaction stages
    const stages = [
      { id: 'prepare', label: 'Prepare' },
      { id: 'sign', label: 'Sign' },
      { id: 'broadcast', label: 'Broadcast' }
    ];
    const currentStage = ref(0);
    
    // Form fields
    const currentDenomination = ref('RDG');
    const amount = ref('');
    const recipientAddress = ref('');
    const saveAddress = ref(false);
    const newAddressName = ref('');
    const isAddressFromSaved = ref(false);
    const useSavedAddress = ref(false);
    const selectedSavedAddressId = ref('');
    
    // Fee settings
    const feePresets = ref({
      low: 0.001,
      medium: 0.005,
      high: 0.01
    });
    const selectedFeePreset = ref('medium');
    const customFee = ref(0.005);
    
    // Transaction data
    const transactionHash = ref('');
    const transactionStatus = ref('');
    const generalError = ref('');
    
    // Validation errors
    const errors = ref({
      amount: '',
      recipientAddress: '',
      newAddressName: ''
    });
    
    // Get data from store
    const store = useStore();
    const availableBalance = computed(() => store.state.walletBalance || 100); // Fallback to 100 if not set
    const rdgToUsdRate = computed(() => store.state.exchangeRate || 1.25); // Fallback to 1.25 if not set
    
    // Get saved addresses from store or use defaults
    const savedAddresses = computed(() => store.state.savedAddresses || [
      { id: 1, name: 'My Wallet', address: 'rdg1qyqszqgpqyqszqgpqyqszqgpqyqszqgpqyqszqgpqyqszqgpqyqs0gep3w' },
      { id: 2, name: 'Exchange', address: 'rdg1qyqszqgpqyqszqgpqyqszqgpqyqszqgpqyqszqgpqyqszqgpqyqs0gep3w' }
    ]);
    
    // Computed properties
    const isFormValid = computed(() => {
      return amount.value > 0 && 
             recipientAddress.value && 
             !errors.value.amount && 
             !errors.value.recipientAddress &&
             !errors.value.newAddressName &&
             parseFloat(amount.value) + getCurrentFee() <= availableBalance.value;
    });
    
    // Currency conversion methods
    const rdgToUsd = (rdgAmount) => {
      if (!rdgAmount) return 0;
      return (parseFloat(rdgAmount) * 100).toFixed(2);
    };
    
    // Methods
    const close = () => {
      emit('close');
      resetForm();
    };
    
    const resetForm = () => {
      currentStage.value = 0;
      currentDenomination.value = 'RDG';
      amount.value = '';
      recipientAddress.value = '';
      saveAddress.value = false;
      newAddressName.value = '';
      isAddressFromSaved.value = false;
      selectedFeePreset.value = 'medium';
      customFee.value = 0.005;
      transactionHash.value = '';
      transactionStatus.value = '';
      generalError.value = '';
      errors.value = {
        amount: '',
        recipientAddress: '',
        newAddressName: ''
      };
    };
    
    // Use the imported utility functions
    const truncateAddress = formatAddress;
    
    const selectSavedAddress = (address) => {
      recipientAddress.value = address.address;
      isAddressFromSaved.value = true;
      saveAddress.value = false;
      validateRecipientAddress();
    };
    
    const onSavedAddressChange = () => {
      if (selectedSavedAddressId.value) {
        const selectedAddress = savedAddresses.value.find(addr => addr.id === selectedSavedAddressId.value);
        if (selectedAddress) {
          selectSavedAddress(selectedAddress);
        }
      }
    };
    
    const getCurrentFee = () => {
      if (selectedFeePreset.value === 'custom') {
        return parseFloat(customFee.value) || 0;
      }
      return feePresets.value[selectedFeePreset.value];
    };
    
    const selectFeePreset = (preset) => {
      selectedFeePreset.value = preset;
      if (preset !== 'custom') {
        customFee.value = feePresets.value[preset];
      }
    };
    
    const getConfirmationTime = () => {
      return estimateConfirmationTime(getCurrentFee(), feePresets.value);
    };
    
    const formatBalance = (balance) => {
      return parseFloat(balance).toFixed(6);
    };
    
    // Validation methods
    const validateAmount = () => {
      errors.value.amount = '';
      
      if (!amount.value) {
        errors.value.amount = 'Amount is required';
        return false;
      }
      
      const numAmount = parseFloat(amount.value);
      if (isNaN(numAmount) || numAmount <= 0) {
        errors.value.amount = 'Amount must be greater than 0';
        return false;
      }
      
      if (numAmount + getCurrentFee() > availableBalance.value) {
        errors.value.amount = 'Insufficient balance';
        return false;
      }
      
      return true;
    };
    
    const validateRecipientAddress = () => {
      errors.value.recipientAddress = '';
      
      if (!recipientAddress.value) {
        errors.value.recipientAddress = 'Recipient address is required';
        return false;
      }
      
      // Use the WASM validate_address function
      if (!validateAddress(recipientAddress.value)) {
        errors.value.recipientAddress = 'Invalid Redgold address';
        return false;
      }
      
      return true;
    };
    
    const validateNewAddressName = () => {
      errors.value.newAddressName = '';
      
      if (saveAddress.value && !newAddressName.value) {
        errors.value.newAddressName = 'Address name is required';
        return false;
      }
      
      return true;
    };
    
    // Transaction methods
    const prepareTx = async () => {
      // Validate all fields
      const isAmountValid = validateAmount();
      const isAddressValid = validateRecipientAddress();
      const isNameValid = validateNewAddressName();
      
      if (!isAmountValid || !isAddressValid || !isNameValid) {
        return;
      }
      
      try {
        generalError.value = '';
        
        // Call the WASM prepare_transaction function
        const txAmount = currentDenomination.value === 'USD' 
          ? usdToRdg(amount.value, rdgToUsdRate.value) 
          : parseFloat(amount.value);
        
        const result = prepareTransaction({
          recipientAddress: recipientAddress.value,
          amount: txAmount,
          fee: getCurrentFee()
        });
        
        if (!result.success) {
          generalError.value = result.error || 'Failed to prepare transaction';
          return;
        }
        
        // Store the prepared transaction
        preparedTransaction.value = result.transaction;
        
        // If saving the address, add it to saved addresses
        if (saveAddress.value && newAddressName.value) {
          const newAddress = {
            id: Date.now(), // Use timestamp as ID
            name: newAddressName.value,
            address: recipientAddress.value
          };
          
          // In a real app, this would update the store
          if (store.state.savedAddresses) {
            store.commit('addSavedAddress', newAddress);
          } else {
            console.log('Saved new address:', newAddress);
          }
        }
        
        // Move to next stage
        currentStage.value = 1;
      } catch (error) {
        generalError.value = error.message || 'Failed to prepare transaction';
        console.error('Error preparing transaction:', error);
      }
    };
    
    const signTx = async () => {
      try {
        generalError.value = '';
        
        // Call the WASM sign_transaction function
        const result = signTransaction({
          transaction: preparedTransaction.value,
          keyName: 'default' // Use default key for now
        });
        
        if (!result.success) {
          generalError.value = result.error || 'Failed to sign transaction';
          return;
        }
        
        // Store the signed transaction
        signedTransaction.value = result.transaction;
        transactionHash.value = result.transaction.hash || 'unknown';
        
        // Move to next stage
        currentStage.value = 2;
        
        // Start broadcasting
        broadcastTx();
      } catch (error) {
        generalError.value = error.message || 'Failed to sign transaction';
        console.error('Error signing transaction:', error);
      }
    };
    
    const broadcastTx = async () => {
      try {
        // Set status to pending
        transactionStatus.value = 'pending';
        generalError.value = '';
        
        // Call the WASM broadcast_transaction function
        const result = broadcastTransaction(signedTransaction.value);
        
        if (!result.success) {
          transactionStatus.value = 'error';
          generalError.value = result.error || 'Failed to broadcast transaction';
          return;
        }
        
        // Update with successful broadcast
        transactionStatus.value = 'success';
        transactionHash.value = result.hash || transactionHash.value;
        
        // Emit transaction complete event
        emit('transaction-complete', {
          hash: transactionHash.value,
          amount: parseFloat(currentDenomination.value === 'USD' 
            ? usdToRdg(amount.value, rdgToUsdRate.value) 
            : amount.value),
          fee: getCurrentFee(),
          recipient: recipientAddress.value,
          timestamp: result.timestamp || Date.now()
        });
        
        // Update balance (in a real app, this would happen via store)
        if (store.state.walletBalance !== undefined) {
          const deductAmount = parseFloat(currentDenomination.value === 'USD' 
            ? usdToRdg(amount.value, rdgToUsdRate.value) 
            : amount.value) + getCurrentFee();
          store.commit('updateWalletBalance', availableBalance.value - deductAmount);
        }
      } catch (error) {
        transactionStatus.value = 'error';
        generalError.value = error.message || 'Failed to broadcast transaction';
        console.error('Error broadcasting transaction:', error);
      }
    };
    
    const copyHash = () => {
      navigator.clipboard.writeText(transactionHash.value)
        .then(() => {
          console.log('Hash copied to clipboard');
        })
        .catch(err => {
          console.error('Failed to copy hash:', err);
        });
    };
    
    const viewTransaction = () => {
      // In a real app, this would navigate to a transaction details page
      console.log('Viewing transaction:', transactionHash.value);
    };
    
    // Watch for changes to validate in real-time
    watch(amount, validateAmount);
    watch(recipientAddress, validateRecipientAddress);
    watch(newAddressName, validateNewAddressName);
    
    // Watch for denomination changes
    watch(currentDenomination, (newDenom) => {
      if (newDenom === 'USD' && amount.value) {
        // Convert RDG to USD
        amount.value = rdgToUsd(amount.value);
      } else if (newDenom === 'RDG' && amount.value) {
        // Convert USD to RDG
        amount.value = usdToRdg(amount.value);
      }
    });
    
    // Transaction data
    const preparedTransaction = ref(null);
    const signedTransaction = ref(null);
    
    // Load fee presets on mount
    onMounted(async () => {
      try {
        // Call the WASM get_transaction_fee_presets function
        const presets = getTransactionFeePresets();
        if (presets && Object.keys(presets).length > 0) {
          feePresets.value = presets;
          // Set default fee to medium
          customFee.value = presets.medium;
        }
      } catch (error) {
        console.error('Error loading fee presets:', error);
      }
    });
    
    return {
      // State
      stages,
      currentStage,
      currentDenomination,
      amount,
      recipientAddress,
      saveAddress,
      newAddressName,
      isAddressFromSaved,
      useSavedAddress,
      selectedSavedAddressId,
      feePresets,
      selectedFeePreset,
      customFee,
      transactionHash,
      transactionStatus,
      generalError,
      errors,
      availableBalance,
      savedAddresses,
      isFormValid,
      
      // Methods
      close,
      truncateAddress,
      selectSavedAddress,
      onSavedAddressChange,
      getCurrentFee,
      selectFeePreset,
      getConfirmationTime,
      formatBalance,
      prepareTransaction: prepareTx,
      signTransaction: signTx,
      copyHash,
      viewTransaction,
      
      // Currency conversion
      rdgToUsd
    };
  }
});
</script>

<style scoped>
.send-modal {
  position: fixed;
  top: 0;
  left: 0;
  width: 100%;
  height: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 100000;
}

/* Field Label Styling - Similar to NET ASSET VALUE but lighter and bolder */
.field-label {
  font-size: 0.85rem;
  color: #e0e0e0;
  text-transform: uppercase;
  letter-spacing: 0.5px;
  font-weight: 700;
  margin-bottom: 8px;
}

/* Address Mode Toggle */
.address-mode-toggle {
  display: flex;
  border-radius: 4px;
  overflow: hidden;
  border: 1px solid #333;
}

.toggle-btn {
  padding: 4px 12px;
  background-color: #2a2a2a;
  border: none;
  color: #999;
  cursor: pointer;
  transition: all 0.2s ease;
}

.toggle-btn.active {
  background-color: #b8860b;
  color: #fff;
}

.toggle-btn:first-child {
  border-right: 1px solid #333;
}

.modal-backdrop {
  position: fixed;
  top: 0;
  left: 0;
  width: 100%;
  height: 100%;
  background-color: rgba(0, 0, 0, 0.5);
  z-index: 100000; /* Same as .send-modal to ensure it covers the sidebar */
}

.modal-content {
  position: relative;
  width: 100%;
  max-width: 650px;
  background-color: #1e1e1e;
  color: #fff;
  border-radius: 0.5rem;
  box-shadow: 0 0.5rem 1rem rgba(0, 0, 0, 0.5);
  z-index: 100001;
}

/* Darker input fields */
.form-control {
  background-color: #121212;
  border-color: #333;
  color: #fff;
}

.form-control:focus {
  background-color: #1a1a1a;
  color: #fff;
  border-color: #b8860b;
  box-shadow: 0 0 0 0.25rem rgba(184, 134, 11, 0.25);
}

/* Placeholder text styling */
.form-control::placeholder {
  color: #999999;
  opacity: 1;
}

.input-group-text {
  background-color: #2a2a2a;
  border-color: #333;
  color: #241c1c;
}

.modal-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0.5rem 1rem; /* Reduced vertical padding */
  border-bottom: 1px solid #333;
}

.modal-title {
  margin-bottom: 10px;
}

.modal-body {
  padding: 1rem;
  max-height: 70vh;
  overflow-y: auto;
}

.modal-footer {
  padding: 1rem;
  border-top: 1px solid #333;
  display: flex;
  justify-content: flex-end;
}

/* Transaction Stages */
.transaction-stages {
  display: flex;
  justify-content: flex-start;
  align-items: center; /* Align with the 'Send' heading */
}

.stage-container {
  padding-top: 10px;
  margin-bottom: -30px;
  display: flex;
  /* justify-content: flex-start; */
  /* position: relative; */
  /* width: 100%; */
  /* padding-bottom: 0; No bottom padding */
  /* margin-bottom: 0; No bottom margin */
}

.stage {
  display: flex;
  flex-direction: column;
  align-items: center;
  position: relative;
  z-index: 1;
  margin: 0 3.2rem;
  /* Remove fixed height to prevent squishing */
  /* padding-bottom: 0; No bottom padding */
}

.stage-number {
  width: 2.2rem;
  height: 2.2rem;
  border-radius: 50%;
  background-color: #333;
  color: #fff;
  display: flex;
  align-items: center;
  justify-content: center;
  /* margin-bottom: 0.1rem; Minimal spacing */
  transition: background-color 0.3s;
  font-weight: 600;
  font-size: 1rem;
}

.stage.active .stage-number {
  background-color: #765500; /* Darker gold color (DarkGoldenrod) */
}

.stage.completed .stage-number {
  background-color: #28a745;
}

.stage-label {
  font-size: 0.7rem; /* Smaller font */
  color: #aaa;
  transition: color 0.3s;
  font-weight: 500;
  /* line-height: 1; Tighter line height */
  /* margin-bottom: 0; No bottom margin */
}

.stage.active .stage-label,
.stage.completed .stage-label {
  color: #fff;
}

.stage-connector {
  position: absolute;
  top: 1.1rem;
  left: 2.2rem;
  width: calc(100% - 2.2rem);
  height: 2px;
  background-color: #333;
  z-index: 0;
}

.stage.active .stage-connector,
.stage.completed .stage-connector {
  background-color: #b8860b; /* Darker gold color (DarkGoldenrod) */
}

/* Transaction Details */
.transaction-details {
  background-color: rgba(0, 0, 0, 0.2);
  border-radius: 0.5rem;
  padding: 1rem;
  margin-bottom: 1rem;
}

.detail-row {
  display: flex;
  justify-content: space-between;
  margin-bottom: 0.5rem;
  padding-bottom: 0.5rem;
  border-bottom: 1px solid #333;
}

.detail-row:last-child {
  margin-bottom: 0;
  padding-bottom: 0;
  border-bottom: none;
}

.detail-label {
  color: #aaa;
}

.hash-preview {
  font-family: monospace;
  word-break: break-all;
}

/* Fee Options */
.fee-options {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
}

/* Override Bootstrap primary button colors to use gold */
.btn-primary {
  background-color: #b8860b !important;
  border-color: #b8860b !important;
}

.btn-outline-primary {
  color: #b8860b !important;
  border-color: #b8860b !important;
}

.btn-outline-primary:hover {
  background-color: rgba(184, 134, 11, 0.1) !important;
}

.text-primary {
  color: #b8860b !important;
}

.spinner-border.text-primary {
  border-color: #b8860b !important;
  border-right-color: transparent !important;
}

/* Balance Info */
.balance-info {
  background-color: rgba(184, 134, 11, 0.1); /* Gold color with opacity */
  border: 1px solid rgba(184, 134, 11, 0.2); /* Gold color with opacity */
  border-radius: 0.5rem;
  padding: 1rem;
}
</style>
