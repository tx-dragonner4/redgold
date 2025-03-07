<template>
  <div class="transaction-buttons mt-3">
    <div class="row g-3">
      <div class="col-md-4">
        <button 
          class="btn btn-primary w-100 transaction-btn" 
          @click="$emit('send')"
        >
          <i class="bi bi-arrow-up-right-circle me-2"></i>
          Send
        </button>
      </div>
      <div class="col-md-4">
        <button 
          class="btn btn-success w-100 transaction-btn" 
          @click="$emit('receive')"
        >
          <i class="bi bi-arrow-down-left-circle me-2"></i>
          Receive
        </button>
      </div>
      <div class="col-md-4">
        <button 
          class="btn btn-info w-100 transaction-btn" 
          @click="$emit('trade')"
        >
          <i class="bi bi-arrow-left-right me-2"></i>
          Trade
        </button>
      </div>
    </div>
  </div>
</template>

<script>
import { defineComponent } from 'vue';

export default defineComponent({
  name: 'TransactionButtons',
  emits: ['send', 'receive', 'trade']
});
</script>

<style scoped>
.transaction-buttons {
  margin-top: auto;
}

.transaction-btn {
  padding: 0.75rem 1rem;
  font-weight: 500;
  transition: all 0.2s ease;
}

.transaction-btn:hover {
  transform: translateY(-2px);
  box-shadow: 0 4px 8px rgba(0, 0, 0, 0.2);
}

.btn-primary {
  background-color: #007bff;
  border-color: #007bff;
}

.btn-success {
  background-color: #28a745;
  border-color: #28a745;
}

.btn-info {
  background-color: #17a2b8;
  border-color: #17a2b8;
  color: white;
}
</style>
