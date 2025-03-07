<template>
  <div class="send-modal" v-if="show">
    <div class="modal-backdrop" @click="close"></div>
    <div class="modal-content">
      <div class="modal-header">
        <h5 class="modal-title">Send {{ currentDenomination }}</h5>
        <button type="button" class="btn-close" @click="close" aria-label="Close"></button>
      </div>
      
      <div class="modal-body">
        <!-- Transaction Stage Indicator -->
        <div class="transaction-stages mb-4">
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
        
        <!-- Stage 1: Prepare Transaction -->
        <div v-if="currentStage === 0" class="transaction-form">
          <!-- Currency Denomination Toggle -->
          <div class="form-group mb-3">
            <label class="form-label">Denomination</label>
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
            <label class="form-label">Amount</label>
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
          
          <!-- Recipient Address -->
          <div class="form-group mb-3">
            <label class="form-label">Recipient Address</label>
            <div class="input-group mb-2">
              <input 
                type="text" 
                class="form-control" 
                v-model="recipientAddress" 
                placeholder="Enter address or select from saved"
                :class="{ 'is-invalid': errors.recipientAddress }"
              />
              <button 
                class="btn btn-outline-secondary dropdown-toggle" 
                type="button" 
                data-bs-toggle="dropdown" 
                aria-expanded="false"
                v-if="savedAddresses.length > 0"
              >
                Saved
              </button>
              <ul class="dropdown-menu dropdown-menu-end" v-if="savedAddresses.length > 0">
                <li v-for="address in savedAddresses" :key="address.id">
                  <a 
                    class="dropdown-item" 
                    href="#" 
                    @click.prevent="selectSavedAddress(address)"
                  >
                    {{ address.name }} - {{ truncateAddress(address.address) }}
                  </a>
                </li>
              </ul>
            </div>
            <small class="form-text text-danger" v-if="errors.recipientAddress">
              {{ errors.recipientAddress }}
            </small>
            
            <!-- Save Address Checkbox -->
            <div class="form-check mb-2" v-if="!isAddressFromSaved && recipientAddress">
              <input 
                class="form-check-input" 
                type="checkbox" 
                id="saveAddressCheck" 
                v-model="saveAddress"
              />
              <label class="form-check-label" for="saveAddressCheck">
                Save this address
              </label>
            </div>
            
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
          
          <!-- Transaction Fee -->
          <div class="form-group mb-3">
            <label class="form-label">Transaction Fee</label>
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
    const store = useStore();
    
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
    
    // Mock data (in a real app, this would come from the store)
    const availableBalance = ref(100); // Mock balance in RDG
    const rdgToUsdRate = ref(1.25); // Mock exchange rate
    
    // Mock saved addresses
    const savedAddresses = ref([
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
    
    const usdToRdg = (usdAmount) => {
      if (!usdAmount) return '0.00';
      return (parseFloat(usdAmount) / rdgToUsdRate.value).toFixed(6);
    };
    
    const rdgToUsd = (rdgAmount) => {
      if (!rdgAmount) return '0.00';
      return (parseFloat(rdgAmount) * rdgToUsdRate.value).toFixed(2);
    };
    
    const truncateAddress = (address) => {
      if (!address) return '';
      return address.substring(0, 8) + '...' + address.substring(address.length - 8);
    };
    
    const selectSavedAddress = (address) => {
      recipientAddress.value = address.address;
      isAddressFromSaved.value = true;
      saveAddress.value = false;
      validateAddress();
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
      const fee = getCurrentFee();
      if (fee >= feePresets.value.high) return '~1 minute';
      if (fee >= feePresets.value.medium) return '~5 minutes';
      return '~15 minutes';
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
    
    const validateAddress = () => {
      errors.value.recipientAddress = '';
      
      if (!recipientAddress.value) {
        errors.value.recipientAddress = 'Recipient address is required';
        return false;
      }
      
      // In a real app, we would call the WASM validate_address function
      // For now, we'll just do a simple check
      if (!recipientAddress.value.startsWith('rdg1') || recipientAddress.value.length < 20) {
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
    const prepareTransaction = async () => {
      // Validate all fields
      const isAmountValid = validateAmount();
      const isAddressValid = validateAddress();
      const isNameValid = validateNewAddressName();
      
      if (!isAmountValid || !isAddressValid || !isNameValid) {
        return;
      }
      
      try {
        // In a real app, we would call the WASM prepare_transaction function
        // For now, we'll just mock it
        console.log('Preparing transaction...');
        console.log('Amount:', amount.value);
        console.log('Recipient:', recipientAddress.value);
        console.log('Fee:', getCurrentFee());
        
        // If saving the address, add it to saved addresses
        if (saveAddress.value && newAddressName.value) {
          const newAddress = {
            id: savedAddresses.value.length + 1,
            name: newAddressName.value,
            address: recipientAddress.value
          };
          savedAddresses.value.push(newAddress);
          console.log('Saved new address:', newAddress);
        }
        
        // Mock successful preparation
        transactionHash.value = 'tx_' + Math.random().toString(36).substring(2, 15);
        
        // Move to next stage
        currentStage.value = 1;
      } catch (error) {
        generalError.value = error.message || 'Failed to prepare transaction';
        console.error('Error preparing transaction:', error);
      }
    };
    
    const signTransaction = async () => {
      try {
        // In a real app, we would call the WASM sign_transaction function
        // For now, we'll just mock it
        console.log('Signing transaction...');
        
        // Mock successful signing
        transactionHash.value = 'signed_' + Math.random().toString(36).substring(2, 15);
        
        // Move to next stage
        currentStage.value = 2;
        
        // Start broadcasting
        broadcastTransaction();
      } catch (error) {
        generalError.value = error.message || 'Failed to sign transaction';
        console.error('Error signing transaction:', error);
      }
    };
    
    const broadcastTransaction = async () => {
      try {
        // Set status to pending
        transactionStatus.value = 'pending';
        
        // In a real app, we would call the WASM broadcast_transaction function
        // For now, we'll just mock it with a delay
        console.log('Broadcasting transaction...');
        
        // Simulate network delay
        await new Promise(resolve => setTimeout(resolve, 2000));
        
        // Mock successful broadcast
        transactionStatus.value = 'success';
        
        // Emit transaction complete event
        emit('transaction-complete', {
          hash: transactionHash.value,
          amount: parseFloat(amount.value),
          fee: getCurrentFee(),
          recipient: recipientAddress.value,
          timestamp: Date.now()
        });
        
        // Update balance (in a real app, this would happen via store)
        availableBalance.value -= (parseFloat(amount.value) + getCurrentFee());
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
    watch(recipientAddress, validateAddress);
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
    
    // Load fee presets on mount
    onMounted(async () => {
      try {
        // In a real app, we would call the WASM get_transaction_fee_presets function
        // For now, we'll just use the default values
        console.log('Loading fee presets...');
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
      usdToRdg,
      rdgToUsd,
      truncateAddress,
      selectSavedAddress,
      getCurrentFee,
      selectFeePreset,
      getConfirmationTime,
      formatBalance,
      prepareTransaction,
      signTransaction,
      copyHash,
      viewTransaction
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
  z-index: 1050;
}

.modal-backdrop {
  position: fixed;
  top: 0;
  left: 0;
  width: 100%;
  height: 100%;
  background-color: rgba(0, 0, 0, 0.5);
}

.modal-content {
  position: relative;
  width: 100%;
  max-width: 600px;
  background-color: #1e1e1e;
  color: #fff;
  border-radius: 0.5rem;
  box-shadow: 0 0.5rem 1rem rgba(0, 0, 0, 0.5);
  z-index: 1051;
}

.modal-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 1rem;
  border-bottom: 1px solid #333;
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
  margin-bottom: 1.5rem;
}

.stage-container {
  display: flex;
  justify-content: space-between;
  position: relative;
  padding: 0 1rem;
}

.stage {
  display: flex;
  flex-direction: column;
  align-items: center;
  position: relative;
  z-index: 1;
}

.stage-number {
  width: 2rem;
  height: 2rem;
  border-radius: 50%;
  background-color: #333;
  color: #fff;
  display: flex;
  align-items: center;
  justify-content: center;
  margin-bottom: 0.5rem;
  transition: background-color 0.3s;
}

.stage.active .stage-number {
  background-color: #007bff;
}

.stage.completed .stage-number {
  background-color: #28a745;
}

.stage-label {
  font-size: 0.8rem;
  color: #aaa;
  transition: color 0.3s;
}

.stage.active .stage-label,
.stage.completed .stage-label {
  color: #fff;
}

.stage-connector {
  position: absolute;
  top: 1rem;
  left: 2rem;
  width: calc(100% - 2rem);
  height: 2px;
  background-color: #333;
  z-index: 0;
}

.stage.active .stage-connector,
.stage.completed .stage-connector {
  background-color: #007bff;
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

/* Balance Info */
.balance-info {
  background-color: rgba(0, 123, 255, 0.1);
  border: 1px solid rgba(0, 123, 255, 0.2);
  border-radius: 0.5rem;
  padding: 1rem;
}
</style>
