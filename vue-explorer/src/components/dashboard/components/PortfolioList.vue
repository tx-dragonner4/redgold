<template>
  <div class="portfolio-list">
    <div class="d-flex justify-content-between align-items-center mb-3">
      <h6 class="section-title mb-0">Portfolio Assets</h6>
      <div>
        <button class="btn btn-sm btn-outline-success me-2" @click="addAsset">
          <i class="bi bi-plus-circle me-1"></i>
          Add Asset
        </button>
        <div class="btn-group btn-group-sm">
          <button 
            class="btn"
            :class="sortBy === 'name' ? 'btn-primary' : 'btn-outline-primary'"
            @click="setSortBy('name')"
          >
            Name
          </button>
          <button 
            class="btn"
            :class="sortBy === 'value' ? 'btn-primary' : 'btn-outline-primary'"
            @click="setSortBy('value')"
          >
            Value
          </button>
          <button 
            class="btn"
            :class="sortBy === 'change' ? 'btn-primary' : 'btn-outline-primary'"
            @click="setSortBy('change')"
          >
            Change
          </button>
        </div>
      </div>
    </div>
    
    <div class="table-responsive">
      <table class="table table-dark table-hover portfolio-table">
        <thead>
          <tr>
            <th>Asset</th>
            <th>Price</th>
            <th>Holdings</th>
            <th>Value</th>
            <th>24h Change</th>
            <th>Actions</th>
          </tr>
        </thead>
        <tbody>
          <tr v-if="sortedPortfolios.length === 0">
            <td colspan="6" class="text-center py-3">No assets in portfolio</td>
          </tr>
          <tr v-for="asset in sortedPortfolios" :key="asset.symbol">
            <td>
              <div class="asset-info d-flex align-items-center">
                <div 
                  class="asset-icon me-2"
                  :style="{ backgroundColor: getAssetColor(asset.symbol) }"
                >
                  {{ asset.symbol.substring(0, 1) }}
                </div>
                <div>
                  <div class="asset-name">{{ asset.name }}</div>
                  <div class="asset-symbol">{{ asset.symbol }}</div>
                </div>
              </div>
            </td>
            <td>{{ formatCurrency(asset.price) }}</td>
            <td>{{ formatAmount(asset.holdings, asset.symbol) }}</td>
            <td>{{ formatCurrency(asset.value) }}</td>
            <td>
              <span 
                :class="getChangeClass(asset.change)"
              >
                {{ formatChange(asset.change) }}
              </span>
            </td>
            <td>
              <button 
                class="btn btn-sm btn-outline-primary me-1" 
                title="Send"
                @click="sendAsset(asset)"
              >
                <i class="bi bi-arrow-up-right"></i>
              </button>
              <button 
                class="btn btn-sm btn-outline-success me-1" 
                title="Receive"
                @click="receiveAsset(asset)"
              >
                <i class="bi bi-arrow-down-left"></i>
              </button>
              <button 
                class="btn btn-sm btn-outline-info" 
                title="Trade"
                @click="tradeAsset(asset)"
              >
                <i class="bi bi-arrow-left-right"></i>
              </button>
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </div>
</template>

<script>
import { defineComponent, ref, computed } from 'vue';

export default defineComponent({
  name: 'PortfolioList',
  props: {
    portfolios: {
      type: Array,
      default: () => []
    },
    currency: {
      type: String,
      default: 'USD'
    }
  },
  setup(props) {
    const sortBy = ref('value');
    const sortDirection = ref('desc');
    
    // Sort portfolios
    const sortedPortfolios = computed(() => {
      if (!props.portfolios || props.portfolios.length === 0) {
        return [];
      }
      
      return [...props.portfolios].sort((a, b) => {
        let comparison = 0;
        
        switch (sortBy.value) {
          case 'name':
            comparison = a.name.localeCompare(b.name);
            break;
          case 'value':
            comparison = a.value - b.value;
            break;
          case 'change':
            comparison = a.change - b.change;
            break;
          default:
            comparison = a.value - b.value;
        }
        
        return sortDirection.value === 'asc' ? comparison : -comparison;
      });
    });
    
    // Set sort by
    const setSortBy = (field) => {
      if (sortBy.value === field) {
        // Toggle sort direction
        sortDirection.value = sortDirection.value === 'asc' ? 'desc' : 'asc';
      } else {
        sortBy.value = field;
        sortDirection.value = 'desc';
      }
    };
    
    // Format currency
    const formatCurrency = (value) => {
      if (props.currency === 'USD') {
        return new Intl.NumberFormat('en-US', {
          style: 'currency',
          currency: 'USD'
        }).format(value);
      } else {
        return `${value.toFixed(6)} ${props.currency}`;
      }
    };
    
    // Format amount
    const formatAmount = (amount, symbol) => {
      if (symbol === 'RDG') {
        return amount.toFixed(6);
      } else if (symbol === 'USDC' || symbol === 'USDT') {
        return amount.toFixed(2);
      } else {
        return amount.toFixed(8);
      }
    };
    
    // Format change
    const formatChange = (change) => {
      const prefix = change >= 0 ? '+' : '';
      return `${prefix}${change.toFixed(2)}%`;
    };
    
    // Get CSS class for change
    const getChangeClass = (change) => {
      if (change > 0) return 'text-success';
      if (change < 0) return 'text-danger';
      return '';
    };
    
    // Get asset color
    const getAssetColor = (symbol) => {
      // Simple hash function to generate a consistent color for a given symbol
      let hash = 0;
      for (let i = 0; i < symbol.length; i++) {
        hash = symbol.charCodeAt(i) + ((hash << 5) - hash);
      }
      
      // Convert to hex color
      let color = '#';
      for (let i = 0; i < 3; i++) {
        const value = (hash >> (i * 8)) & 0xFF;
        color += ('00' + value.toString(16)).substr(-2);
      }
      
      return color;
    };
    
    // Add asset
    const addAsset = () => {
      console.log('Add asset');
      // In a real app, this would open a modal to add a new asset
    };
    
    // Send asset
    const sendAsset = (asset) => {
      console.log('Send asset:', asset);
      // In a real app, this would open the send modal with the asset pre-selected
    };
    
    // Receive asset
    const receiveAsset = (asset) => {
      console.log('Receive asset:', asset);
      // In a real app, this would open the receive modal with the asset pre-selected
    };
    
    // Trade asset
    const tradeAsset = (asset) => {
      console.log('Trade asset:', asset);
      // In a real app, this would open the trade modal with the asset pre-selected
    };
    
    return {
      sortBy,
      sortDirection,
      sortedPortfolios,
      setSortBy,
      formatCurrency,
      formatAmount,
      formatChange,
      getChangeClass,
      getAssetColor,
      addAsset,
      sendAsset,
      receiveAsset,
      tradeAsset
    };
  }
});
</script>

<style scoped>
.portfolio-list {
  background-color: #121212;
  border-radius: 0.5rem;
  padding: 1rem;
}

.section-title {
  font-size: 1.1rem;
  font-weight: 600;
  color: #f8f9fa;
}

.portfolio-table {
  margin-bottom: 0;
  font-size: 0.9rem;
}

.portfolio-table th {
  font-weight: 500;
  color: #adb5bd;
  border-color: #2c2c2c;
}

.portfolio-table td {
  vertical-align: middle;
  border-color: #2c2c2c;
}

.asset-info {
  display: flex;
  align-items: center;
}

.asset-icon {
  width: 2rem;
  height: 2rem;
  border-radius: 50%;
  display: flex;
  align-items: center;
  justify-content: center;
  font-weight: 600;
  color: white;
}

.asset-name {
  font-weight: 500;
}

.asset-symbol {
  font-size: 0.8rem;
  color: #adb5bd;
}

.text-success {
  color: #28a745;
}

.text-danger {
  color: #dc3545;
}
</style>
