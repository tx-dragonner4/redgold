<template>
  <div class="portfolio-chart">
    <div class="chart-header d-flex justify-content-between align-items-center mb-3">
      <h6 class="section-title mb-0">Portfolio Performance</h6>
      
      <!-- Time Range Selector -->
      <div class="time-range-selector">
        <div class="btn-group btn-group-sm">
          <button 
            v-for="range in timeRanges" 
            :key="range.value"
            class="btn"
            :class="selectedTimeRange === range.value ? 'btn-primary' : 'btn-outline-primary'"
            @click="$emit('update:selectedTimeRange', range.value)"
          >
            {{ range.label }}
          </button>
        </div>
      </div>
    </div>
    
    <!-- Chart Canvas -->
    <div class="chart-container">
      <canvas ref="chartCanvas"></canvas>
    </div>
  </div>
</template>

<script>
import { defineComponent, ref, onMounted, watch, computed } from 'vue';
import Chart from 'chart.js/auto';

export default defineComponent({
  name: 'PortfolioChart',
  props: {
    timeRanges: {
      type: Array,
      required: true
    },
    selectedTimeRange: {
      type: String,
      required: true
    },
    timeRangeData: {
      type: Object,
      required: true
    },
    timeRangeLabels: {
      type: Object,
      required: true
    },
    currency: {
      type: String,
      default: 'USD'
    }
  },
  emits: ['update:selectedTimeRange'],
  setup(props) {
    const chartCanvas = ref(null);
    let chart = null;
    
    // Format currency for chart tooltips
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
    
    // Get current data based on selected time range
    const currentData = computed(() => {
      return props.timeRangeData[props.selectedTimeRange] || [];
    });
    
    // Get current labels based on selected time range
    const currentLabels = computed(() => {
      return props.timeRangeLabels[props.selectedTimeRange] || [];
    });
    
    // Calculate percentage change
    const percentageChange = computed(() => {
      if (!currentData.value || currentData.value.length < 2) {
        return 0;
      }
      
      const firstValue = currentData.value[0];
      const lastValue = currentData.value[currentData.value.length - 1];
      
      return ((lastValue - firstValue) / firstValue) * 100;
    });
    
    // Initialize chart
    const initChart = () => {
      if (!chartCanvas.value) return;
      
      const ctx = chartCanvas.value.getContext('2d');
      
      // Destroy existing chart if it exists
      if (chart) {
        chart.destroy();
      }
      
      // Create gradient for chart background
      const gradient = ctx.createLinearGradient(0, 0, 0, 300);
      gradient.addColorStop(0, 'rgba(54, 162, 235, 0.2)');
      gradient.addColorStop(1, 'rgba(54, 162, 235, 0)');
      
      // Create new chart
      chart = new Chart(ctx, {
        type: 'line',
        data: {
          labels: currentLabels.value,
          datasets: [{
            label: 'Portfolio Value',
            data: currentData.value,
            borderColor: 'rgba(54, 162, 235, 1)',
            backgroundColor: gradient,
            borderWidth: 2,
            pointBackgroundColor: 'rgba(54, 162, 235, 1)',
            pointBorderColor: '#fff',
            pointBorderWidth: 1,
            pointRadius: 3,
            pointHoverRadius: 5,
            tension: 0.4,
            fill: true
          }]
        },
        options: {
          responsive: true,
          maintainAspectRatio: false,
          plugins: {
            legend: {
              display: false
            },
            tooltip: {
              callbacks: {
                label: (context) => {
                  return `Value: ${formatCurrency(context.parsed.y)}`;
                }
              }
            }
          },
          scales: {
            x: {
              grid: {
                display: false,
                drawBorder: false
              },
              ticks: {
                color: '#adb5bd'
              }
            },
            y: {
              grid: {
                color: 'rgba(255, 255, 255, 0.05)',
                drawBorder: false
              },
              ticks: {
                color: '#adb5bd',
                callback: (value) => {
                  return formatCurrency(value);
                }
              }
            }
          }
        }
      });
    };
    
    // Update chart data
    const updateChart = () => {
      if (!chart) {
        initChart();
        return;
      }
      
      chart.data.labels = currentLabels.value;
      chart.data.datasets[0].data = currentData.value;
      chart.update();
    };
    
    // Watch for changes in selected time range
    watch(() => props.selectedTimeRange, () => {
      updateChart();
    });
    
    // Initialize chart on mount
    onMounted(() => {
      initChart();
      
      // Handle window resize
      window.addEventListener('resize', updateChart);
    });
    
    return {
      chartCanvas,
      percentageChange,
      formatCurrency
    };
  }
});
</script>

<style scoped>
.portfolio-chart {
  padding: 0.5rem;
}

.section-title {
  font-size: 1rem;
  font-weight: 600;
  color: #f8f9fa;
}

.time-range-selector .btn {
  padding: 0.25rem 0.5rem;
  font-size: 0.75rem;
}

.chart-container {
  position: relative;
  height: 200px;
  width: 100%;
}
</style>
