<template>
  <div class="gainers-losers">
    <h6 class="section-title mb-3">Top Movers</h6>
    
    <div class="movers-container">
      <!-- Gainers Section -->
      <div class="gainers mb-3">
        <div class="movers-header text-success">
          <i class="bi bi-graph-up-arrow me-1"></i>
          Top Gainers
        </div>
        
        <div class="movers-list" v-if="gainers && gainers.length > 0">
          <div 
            v-for="asset in gainers.slice(0, 3)" 
            :key="asset.symbol"
            class="mover-item"
          >
            <div class="mover-symbol">{{ asset.symbol }}</div>
            <div class="mover-change text-success">
              +{{ asset.change }}%
            </div>
          </div>
        </div>
        
        <div v-else class="empty-state">
          <span class="text-muted">No data</span>
        </div>
      </div>
      
      <!-- Losers Section -->
      <div class="losers">
        <div class="movers-header text-danger">
          <i class="bi bi-graph-down-arrow me-1"></i>
          Top Losers
        </div>
        
        <div class="movers-list" v-if="losers && losers.length > 0">
          <div 
            v-for="asset in losers.slice(0, 3)" 
            :key="asset.symbol"
            class="mover-item"
          >
            <div class="mover-symbol">{{ asset.symbol }}</div>
            <div class="mover-change text-danger">
              {{ asset.change }}%
            </div>
          </div>
        </div>
        
        <div v-else class="empty-state">
          <span class="text-muted">No data</span>
        </div>
      </div>
    </div>
  </div>
</template>

<script>
import { defineComponent } from 'vue';

export default defineComponent({
  name: 'GainersLosers',
  props: {
    gainers: {
      type: Array,
      default: () => []
    },
    losers: {
      type: Array,
      default: () => []
    }
  }
});
</script>

<style scoped>
.gainers-losers {
  padding: 0.5rem;
}

.section-title {
  font-size: 1rem;
  font-weight: 600;
  color: #f8f9fa;
}

.movers-container {
  display: flex;
  flex-direction: column;
}

.movers-header {
  font-size: 0.85rem;
  font-weight: 600;
  margin-bottom: 0.5rem;
  display: flex;
  align-items: center;
}

.movers-list {
  background-color: rgba(0, 0, 0, 0.2);
  border-radius: 0.5rem;
  padding: 0.5rem;
}

.mover-item {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 0.25rem 0;
  font-size: 0.8rem;
  border-bottom: 1px solid rgba(255, 255, 255, 0.1);
}

.mover-item:last-child {
  border-bottom: none;
}

.mover-symbol {
  font-weight: 500;
}

.mover-change {
  font-weight: 600;
}

.empty-state {
  background-color: rgba(0, 0, 0, 0.2);
  border-radius: 0.5rem;
  padding: 1rem;
  text-align: center;
  font-size: 0.8rem;
}

.text-success {
  color: #28a745;
}

.text-danger {
  color: #dc3545;
}
</style>
