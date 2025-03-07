<template>
  <div class="asset-allocation">
    <h6 class="section-title mb-3">Asset Allocation</h6>
    
    <!-- Asset Allocation Chart -->
    <div class="allocation-chart mb-3" v-if="assetAllocation && assetAllocation.length > 0">
      <div class="chart-container">
        <div 
          v-for="asset in assetAllocation" 
          :key="asset.symbol"
          class="chart-segment"
          :style="{ 
            width: `${asset.percentage}%`, 
            backgroundColor: asset.color || getRandomColor(asset.symbol)
          }"
          :title="`${asset.name}: ${asset.percentage}%`"
        ></div>
      </div>
      
      <!-- Legend -->
      <div class="chart-legend mt-2">
        <div 
          v-for="asset in assetAllocation" 
          :key="asset.symbol"
          class="legend-item"
        >
          <div 
            class="legend-color" 
            :style="{ backgroundColor: asset.color || getRandomColor(asset.symbol) }"
          ></div>
          <div class="legend-text">
            {{ asset.symbol }} ({{ asset.percentage }}%)
          </div>
        </div>
      </div>
    </div>
    
    <!-- Empty State -->
    <div v-else class="empty-state text-center p-3">
      <p class="text-muted">No assets in portfolio</p>
    </div>
    
    <!-- Total Value -->
    <div class="total-value mt-3">
      <div class="d-flex justify-content-between">
        <span>Total Value:</span>
        <span class="fw-bold">{{ formatCurrency(totalValue) }}</span>
      </div>
    </div>
  </div>
</template>

<script>
import { defineComponent, computed } from 'vue';

export default defineComponent({
  name: 'AssetAllocation',
  props: {
    assetAllocation: {
      type: Array,
      default: () => []
    },
    currency: {
      type: String,
      default: 'USD'
    }
  },
  setup(props) {
    // Calculate total value
    const totalValue = computed(() => {
      if (!props.assetAllocation || props.assetAllocation.length === 0) {
        return 0;
      }
      
      return props.assetAllocation.reduce((total, asset) => {
        return total + (asset.value || 0);
      }, 0);
    });
    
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
    
    // Generate a random color based on asset symbol
    const getRandomColor = (symbol) => {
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
    
    return {
      totalValue,
      formatCurrency,
      getRandomColor
    };
  }
});
</script>

<style scoped>
.asset-allocation {
  padding: 0.5rem;
}

.section-title {
  font-size: 1rem;
  font-weight: 600;
  color: #f8f9fa;
}

.allocation-chart {
  width: 100%;
}

.chart-container {
  display: flex;
  height: 20px;
  width: 100%;
  border-radius: 10px;
  overflow: hidden;
}

.chart-segment {
  height: 100%;
  transition: width 0.5s ease;
}

.chart-legend {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
}

.legend-item {
  display: flex;
  align-items: center;
  margin-right: 0.75rem;
  font-size: 0.75rem;
}

.legend-color {
  width: 10px;
  height: 10px;
  border-radius: 2px;
  margin-right: 0.25rem;
}

.legend-text {
  color: #adb5bd;
}

.empty-state {
  background-color: rgba(0, 0, 0, 0.2);
  border-radius: 0.5rem;
  min-height: 100px;
  display: flex;
  align-items: center;
  justify-content: center;
}

.total-value {
  font-size: 0.9rem;
  padding: 0.5rem;
  background-color: rgba(0, 0, 0, 0.2);
  border-radius: 0.5rem;
}
</style>
