<template>
  <div class="key-metrics">
    <h6 class="section-title mb-3">Key Metrics</h6>
    
    <div class="metrics-grid">
      <!-- Daily Change -->
      <div class="metric-item">
        <div class="metric-label">24h Change</div>
        <div 
          class="metric-value" 
          :class="getDailyChangeClass(keyMetrics.dailyChange)"
        >
          {{ keyMetrics.dailyChange }}
        </div>
      </div>
      
      <!-- Weekly High/Low -->
      <div class="metric-item">
        <div class="metric-label">7d High/Low</div>
        <div class="metric-value">{{ keyMetrics.weeklyHighLow }}</div>
      </div>
      
      <!-- Monthly Change -->
      <div class="metric-item">
        <div class="metric-label">30d Change</div>
        <div 
          class="metric-value"
          :class="getMonthlyChangeClass(keyMetrics.monthlyChange)"
        >
          {{ keyMetrics.monthlyChange }}
        </div>
      </div>
      
      <!-- Number of Assets -->
      <div class="metric-item">
        <div class="metric-label">Assets</div>
        <div class="metric-value">{{ keyMetrics.numAssets }}</div>
      </div>
      
      <!-- Days Since Max -->
      <div class="metric-item">
        <div class="metric-label">Days Since ATH</div>
        <div class="metric-value">{{ keyMetrics.daysSinceMax }}</div>
      </div>
      
      <!-- Portfolio Age -->
      <div class="metric-item">
        <div class="metric-label">Portfolio Age</div>
        <div class="metric-value">{{ keyMetrics.portfolioAge }}</div>
      </div>
    </div>
  </div>
</template>

<script>
import { defineComponent } from 'vue';

export default defineComponent({
  name: 'KeyMetrics',
  props: {
    keyMetrics: {
      type: Object,
      default: () => ({
        dailyChange: '0.0%',
        weeklyHighLow: '$0.0 / $0.0',
        monthlyChange: '0.0%',
        numAssets: '0',
        daysSinceMax: '0',
        portfolioAge: '0 days'
      })
    }
  },
  setup() {
    // Determine CSS class for daily change
    const getDailyChangeClass = (change) => {
      if (!change) return '';
      
      const numericChange = parseFloat(change);
      if (isNaN(numericChange)) return '';
      
      if (numericChange > 0) return 'text-success';
      if (numericChange < 0) return 'text-danger';
      return '';
    };
    
    // Determine CSS class for monthly change
    const getMonthlyChangeClass = (change) => {
      if (!change) return '';
      
      const numericChange = parseFloat(change);
      if (isNaN(numericChange)) return '';
      
      if (numericChange > 0) return 'text-success';
      if (numericChange < 0) return 'text-danger';
      return '';
    };
    
    return {
      getDailyChangeClass,
      getMonthlyChangeClass
    };
  }
});
</script>

<style scoped>
.key-metrics {
  padding: 0.5rem;
  background-color: rgba(0, 0, 0, 0.2);
  border-radius: 0.5rem;
}

.section-title {
  font-size: 1rem;
  font-weight: 600;
  color: #f8f9fa;
}

.metrics-grid {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 1rem;
}

.metric-item {
  text-align: center;
}

.metric-label {
  font-size: 0.75rem;
  color: #adb5bd;
  margin-bottom: 0.25rem;
}

.metric-value {
  font-size: 0.9rem;
  font-weight: 600;
}

.text-success {
  color: #28a745;
}

.text-danger {
  color: #dc3545;
}

@media (max-width: 768px) {
  .metrics-grid {
    grid-template-columns: repeat(2, 1fr);
  }
}
</style>
