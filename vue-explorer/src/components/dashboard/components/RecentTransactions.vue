<template>
  <div class="recent-transactions mb-4">
    <div class="d-flex justify-content-between align-items-center mb-3">
      <h6 class="section-title mb-0">Recent Transactions</h6>
      <button class="btn btn-sm btn-outline-primary" @click="viewAllTransactions">
        View All
      </button>
    </div>
    
    <div class="table-responsive">
      <table class="table table-dark table-hover transaction-table">
        <thead>
          <tr>
            <th>Date</th>
            <th>Type</th>
            <th>Asset</th>
            <th>Amount</th>
            <th>Status</th>
            <th>Actions</th>
          </tr>
        </thead>
        <tbody>
          <tr v-if="transactions.length === 0">
            <td colspan="6" class="text-center py-3">No recent transactions</td>
          </tr>
          <tr 
            v-for="(tx, index) in transactions.slice(0, maxVisibleTransactions)" 
            :key="index"
            :class="{ 'pending': tx.status === 'Pending' }"
          >
            <td>{{ formatDate(tx.date) }}</td>
            <td>
              <span 
                class="transaction-type" 
                :class="getTypeClass(tx.type)"
              >
                {{ tx.type }}
              </span>
            </td>
            <td>{{ tx.asset }}</td>
            <td>{{ formatAmount(tx.amount, tx.asset) }}</td>
            <td>
              <span 
                class="status-badge"
                :class="getStatusClass(tx.status)"
              >
                {{ tx.status }}
              </span>
            </td>
            <td>
              <button 
                class="btn btn-sm btn-outline-info me-1" 
                title="View Details"
                @click="viewTransaction(tx)"
              >
                <i class="bi bi-eye"></i>
              </button>
              <button 
                v-if="tx.hash"
                class="btn btn-sm btn-outline-secondary" 
                title="Copy Hash"
                @click="copyHash(tx.hash)"
              >
                <i class="bi bi-clipboard"></i>
              </button>
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </div>
</template>

<script>
import { defineComponent, ref } from 'vue';

export default defineComponent({
  name: 'RecentTransactions',
  props: {
    transactions: {
      type: Array,
      default: () => []
    },
    currency: {
      type: String,
      default: 'USD'
    }
  },
  setup() {
    const maxVisibleTransactions = ref(5);
    
    // Format date
    const formatDate = (date) => {
      if (!date) return '';
      
      const d = new Date(date);
      return d.toLocaleDateString('en-US', {
        month: 'short',
        day: 'numeric',
        year: 'numeric'
      });
    };
    
    // Format amount
    const formatAmount = (amount, asset) => {
      if (asset === 'RDG') {
        return amount.toFixed(6) + ' ' + asset;
      } else if (asset === 'USDC' || asset === 'USDT') {
        return '$' + amount.toFixed(2);
      } else {
        return amount.toFixed(8) + ' ' + asset;
      }
    };
    
    // Get CSS class for transaction type
    const getTypeClass = (type) => {
      switch (type.toLowerCase()) {
        case 'send':
          return 'type-send';
        case 'receive':
          return 'type-receive';
        case 'trade':
          return 'type-trade';
        default:
          return '';
      }
    };
    
    // Get CSS class for transaction status
    const getStatusClass = (status) => {
      switch (status.toLowerCase()) {
        case 'completed':
          return 'status-completed';
        case 'pending':
          return 'status-pending';
        case 'failed':
          return 'status-failed';
        default:
          return '';
      }
    };
    
    // View transaction details
    const viewTransaction = (tx) => {
      console.log('View transaction details:', tx);
      // In a real app, this would navigate to a transaction details page
      // or open a modal with transaction details
    };
    
    // Copy transaction hash to clipboard
    const copyHash = (hash) => {
      navigator.clipboard.writeText(hash)
        .then(() => {
          console.log('Hash copied to clipboard');
        })
        .catch(err => {
          console.error('Failed to copy hash:', err);
        });
    };
    
    // View all transactions
    const viewAllTransactions = () => {
      console.log('View all transactions');
      // In a real app, this would navigate to a transactions history page
    };
    
    return {
      maxVisibleTransactions,
      formatDate,
      formatAmount,
      getTypeClass,
      getStatusClass,
      viewTransaction,
      copyHash,
      viewAllTransactions
    };
  }
});
</script>

<style scoped>
.recent-transactions {
  background-color: #121212;
  border-radius: 0.5rem;
  padding: 1rem;
}

.section-title {
  font-size: 1.1rem;
  font-weight: 600;
  color: #f8f9fa;
}

.transaction-table {
  margin-bottom: 0;
  font-size: 0.9rem;
}

.transaction-table th {
  font-weight: 500;
  color: #adb5bd;
  border-color: #2c2c2c;
}

.transaction-table td {
  vertical-align: middle;
  border-color: #2c2c2c;
}

.transaction-type {
  display: inline-block;
  padding: 0.25rem 0.5rem;
  border-radius: 0.25rem;
  font-size: 0.8rem;
  font-weight: 500;
}

.type-send {
  background-color: rgba(220, 53, 69, 0.2);
  color: #dc3545;
}

.type-receive {
  background-color: rgba(40, 167, 69, 0.2);
  color: #28a745;
}

.type-trade {
  background-color: rgba(23, 162, 184, 0.2);
  color: #17a2b8;
}

.status-badge {
  display: inline-block;
  padding: 0.25rem 0.5rem;
  border-radius: 0.25rem;
  font-size: 0.8rem;
  font-weight: 500;
}

.status-completed {
  background-color: rgba(40, 167, 69, 0.2);
  color: #28a745;
}

.status-pending {
  background-color: rgba(255, 193, 7, 0.2);
  color: #ffc107;
}

.status-failed {
  background-color: rgba(220, 53, 69, 0.2);
  color: #dc3545;
}

tr.pending {
  background-color: rgba(255, 193, 7, 0.05);
}
</style>
