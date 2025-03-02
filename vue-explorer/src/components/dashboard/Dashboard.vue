<template>
  <div>
    <div class="d-flex align-items-center dashboard-header">
      <h3 class="mb-0 ms-3">Dashboard</h3>
      <button class="btn btn-outline-secondary btn-sm ms-3 d-flex align-items-center refresh-btn" @click="refreshDashboard">
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <path d="M23 4v6h-6"></path>
          <path d="M1 20v-6h6"></path>
          <path d="M3.51 9a9 9 0 0 1 14.85-3.36L23 10"></path>
          <path d="M1 14l4.64 4.36A9 9 0 0 0 20.49 15"></path>
        </svg>
        <span class="ms-1">Refresh</span>
      </button>
    </div>
    <!-- Main Dashboard Section -->
    <div class="card text-white mt-3" style="background-color: #121212;">
      <div class="card-body">
        <div v-if="portfolios.length === 0" class="text-center py-4">
          <p>You don't have any portfolios yet.</p>
          <p>Create your first portfolio to get started.</p>
        </div>
        <div v-else>
          <!-- New Dashboard Layout -->
          <div class="dashboard-main mb-4">
            <div class="row">
              <!-- Left Section: Balance and Buttons -->
              <div class="col-md-6">
                <div class="balance-section p-3 border border-secondary rounded d-flex flex-column">
                  <div class="row" style="margin-bottom: -10px;">
                    <!-- Asset Allocation (Left) -->
                    <div class="col-md-6">
                      <div class="asset-allocation">
                        <div class="asset-allocation-label">Asset Allocation</div>
                        <div class="allocation-items">
                          <div class="allocation-item">
                            <div class="allocation-header">
                              <span class="allocation-name">BTC</span>
                              <span class="allocation-value positive">{{ formatCurrencyAbbreviated(10500, currency) }}</span>
                              <span class="allocation-percentage">35%</span>
                            </div>
                            <div class="allocation-bar-container">
                              <div class="allocation-bar" style="width: 35%; background-color: #8b6914;"></div>
                            </div>
                          </div>
                          <div class="allocation-item">
                            <div class="allocation-header">
                              <span class="allocation-name">ETH</span>
                              <span class="allocation-value positive">{{ formatCurrencyAbbreviated(7500, currency) }}</span>
                              <span class="allocation-percentage">25%</span>
                            </div>
                            <div class="allocation-bar-container">
                              <div class="allocation-bar" style="width: 25%; background-color: #1e88e5;"></div>
                            </div>
                          </div>
                          <div class="allocation-item">
                            <div class="allocation-header">
                              <span class="allocation-name">SOL</span>
                              <span class="allocation-value positive">{{ formatCurrencyAbbreviated(4500, currency) }}</span>
                              <span class="allocation-percentage">15%</span>
                            </div>
                            <div class="allocation-bar-container">
                              <div class="allocation-bar" style="width: 15%; background-color: #9c27b0;"></div>
                            </div>
                          </div>
                          <div class="allocation-item">
                            <div class="allocation-header">
                              <span class="allocation-name">DOT</span>
                              <span class="allocation-value positive">{{ formatCurrencyAbbreviated(3000, currency) }}</span>
                              <span class="allocation-percentage">10%</span>
                            </div>
                            <div class="allocation-bar-container">
                              <div class="allocation-bar" style="width: 10%; background-color: #e91e63;"></div>
                            </div>
                          </div>
                          <div class="allocation-item">
                            <div class="allocation-header">
                              <span class="allocation-name">USDC</span>
                              <span class="allocation-value positive">{{ formatCurrencyAbbreviated(3000, currency) }}</span>
                              <span class="allocation-percentage">10%</span>
                            </div>
                            <div class="allocation-bar-container">
                              <div class="allocation-bar" style="width: 10%; background-color: #43a047;"></div>
                            </div>
                          </div>
                          <div class="allocation-item">
                            <div class="allocation-header">
                              <span class="allocation-name">Other</span>
                              <span class="allocation-value positive">{{ formatCurrencyAbbreviated(1500, currency) }}</span>
                              <span class="allocation-percentage">5%</span>
                            </div>
                            <div class="allocation-bar-container">
                              <div class="allocation-bar" style="width: 5%; background-color: #e53935;"></div>
                            </div>
                          </div>
                        </div>
                      </div>
                    </div>
                    
                    <!-- Gainers/Losers (Right) -->
                    <div class="col-md-6">
                      <div class="gainers-losers">
                        <div class="gainers-losers-label">Gainers</div>
                        <div class="gainers-section">
                          <div class="market-item">
                            <span class="market-name">BTC</span>
                            <span class="market-value positive">
                              <span class="triangle">▲</span> $1,250.00
                            </span>
                          </div>
                          <div class="market-item">
                            <span class="market-name">ETH</span>
                            <span class="market-value positive">
                              <span class="triangle">▲</span> $420.50
                            </span>
                          </div>
                          <div class="market-item">
                            <span class="market-name">DOT</span>
                            <span class="market-value positive">
                              <span class="triangle">▲</span> $75.20
                            </span>
                          </div>
                          <div class="market-item">
                            <span class="market-name">ADA</span>
                            <span class="market-value positive">
                              <span class="triangle">▲</span> $62.80
                            </span>
                          </div>
                          <div class="market-item">
                            <span class="market-name">MATIC</span>
                            <span class="market-value positive">
                              <span class="triangle">▲</span> $45.75
                            </span>
                          </div>
                        </div>
                        <div class="gainers-losers-label losers-label mt-2">Losers</div>
                        <div class="losers-section">
                          <div class="market-item">
                            <span class="market-name">XRP</span>
                            <span class="market-value negative">
                              <span class="triangle">▼</span> $85.30
                            </span>
                          </div>
                          <div class="market-item">
                            <span class="market-name">SOL</span>
                            <span class="market-value negative">
                              <span class="triangle">▼</span> $32.75
                            </span>
                          </div>
                          <div class="market-item">
                            <span class="market-name">AVAX</span>
                            <span class="market-value negative">
                              <span class="triangle">▼</span> $18.45
                            </span>
                          </div>
                          <div class="market-item">
                            <span class="market-name">LINK</span>
                            <span class="market-value negative">
                              <span class="triangle">▼</span> $24.60
                            </span>
                          </div>
                          <div class="market-item">
                            <span class="market-name">DOT</span>
                            <span class="market-value negative">
                              <span class="triangle">▼</span> $15.20
                            </span>
                          </div>
                        </div>
                      </div>
                    </div>
                  </div>
                  
                  <div class="d-flex gap-2 mt-3 mb-3 transaction-buttons">
                    <button class="btn flex-grow-1 py-1 px-3 send-button">
                      <span class="button-text">Send</span>
                      <svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" fill="currentColor" class="bi bi-upload button-icon" viewBox="0 0 16 16">
                        <path d="M.5 9.9a.5.5 0 0 1 .5.5v2.5a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-2.5a.5.5 0 0 1 1 0v2.5a2 2 0 0 1-2 2H2a2 2 0 0 1-2-2v-2.5a.5.5 0 0 1 .5-.5z"/>
                        <path d="M7.646 1.146a.5.5 0 0 1 .708 0l3 3a.5.5 0 0 1-.708.708L8.5 2.707V11.5a.5.5 0 0 1-1 0V2.707L5.354 4.854a.5.5 0 1 1-.708-.708l3-3z"/>
                      </svg>
                    </button>
                    <button class="btn flex-grow-1 py-1 px-3 receive-button">
                      <span class="button-text">Receive</span>
                      <svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" fill="currentColor" class="bi bi-download button-icon" viewBox="0 0 16 16">
                        <path d="M.5 9.9a.5.5 0 0 1 .5.5v2.5a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-2.5a.5.5 0 0 1 1 0v2.5a2 2 0 0 1-2 2H2a2 2 0 0 1-2-2v-2.5a.5.5 0 0 1 .5-.5z"/>
                        <path d="M7.646 11.854a.5.5 0 0 0 .708 0l3-3a.5.5 0 0 0-.708-.708L8.5 10.293V1.5a.5.5 0 0 0-1 0v8.793L5.354 8.146a.5.5 0 1 0-.708.708l3 3z"/>
                      </svg>
                    </button>
                  </div>
                  
                  <button class="btn btn-outline-light w-100 py-2 mt-auto trade-button">
                    <svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" fill="currentColor" class="bi bi-arrow-left-right me-2" viewBox="0 0 16 16">
                      <path fill-rule="evenodd" d="M1 11.5a.5.5 0 0 0 .5.5h11.793l-3.147 3.146a.5.5 0 0 0 .708.708l4-4a.5.5 0 0 0 0-.708l-4-4a.5.5 0 0 0-.708.708L13.293 11H1.5a.5.5 0 0 0-.5.5zm14-7a.5.5 0 0 1-.5.5H2.707l3.147 3.146a.5.5 0 1 1-.708.708l-4-4a.5.5 0 0 1 0-.708l4-4a.5.5 0 1 1 .708.708L2.707 4H14.5a.5.5 0 0 1 .5.5z"/>
                    </svg>
                    Trade
                  </button>
                </div>
              </div>
              
              <!-- Right Section: Chart -->
              <div class="col-md-6">
                <div class="chart-section p-3 border border-secondary rounded h-100 d-flex flex-column">
                  <div class="d-flex justify-content-between align-items-center mb-2">
                    <div class="gainers-losers-label mb-0">Net Asset Value</div>
                    <div class="time-range-buttons">
                      <button 
                        v-for="range in timeRanges" 
                        :key="range.value" 
                        class="btn btn-sm time-range-btn" 
                        :class="{ active: selectedTimeRange === range.value }"
                        @click="setTimeRange(range.value)">
                        {{ range.label }}
                      </button>
                    </div>
                  </div>
                  <div class="chart-container" style="height: 220px;">
                    <Line
                      :data="chartData"
                      :options="chartOptions"
                    />
                  </div>
                  <!-- Key Metrics Summary -->
                  <div class="key-metrics-summary mt-auto p-2 mb-0">
                    <div class="d-flex justify-content-between mb-0">
                      <div class="metric-item">
                        <div class="metric-label">24h Change</div>
                        <div class="metric-value positive">+5.2%</div>
                      </div>
                      <div class="metric-item">
                        <div class="metric-label">7d High/Low</div>
                        <div class="metric-value">$62.5k / $58.2k</div>
                      </div>
                      <div class="metric-item">
                        <div class="metric-label">Monthly Change</div>
                        <div class="metric-value positive">+12.8%</div>
                      </div>
                    </div>
                    <div class="d-flex justify-content-between mt-2 mb-0">
                      <div class="metric-item">
                        <div class="metric-label">Num Assets</div>
                        <div class="metric-value">6</div>
                      </div>
                      <div class="metric-item">
                        <div class="metric-label">Days Since Max</div>
                        <div class="metric-value">12</div>
                      </div>
                      <div class="metric-item">
                        <div class="metric-label">Portfolio Age</div>
                        <div class="metric-value">186 days</div>
                      </div>
                    </div>
                  </div>
                </div>
              </div>
            </div>
          </div>
          
          <!-- Recent Transactions -->
          <div class="recent-transactions">
            <h5 class="mb-3">Recent Transactions</h5>
            <div class="table-responsive">
              <table class="table table-dark table-hover">
                <thead>
                  <tr>
                    <th>Date</th>
                    <th>Type</th>
                    <th>Asset</th>
                    <th>Amount</th>
                    <th>Status</th>
                  </tr>
                </thead>
                <tbody>
                  <tr v-if="recentTransactions.length === 0">
                    <td colspan="5" class="text-center">No recent transactions</td>
                  </tr>
                  <tr v-for="(tx, index) in recentTransactions" :key="index">
                    <td>{{ formatDate(tx.date) }}</td>
                    <td>
                      <span :class="getTransactionTypeClass(tx.type)">{{ tx.type }}</span>
                    </td>
                    <td>{{ tx.asset }}</td>
                    <td>{{ formatCurrency(tx.amount, currency) }}</td>
                    <td>
                      <span :class="getStatusBadgeClass(tx.status)">{{ tx.status }}</span>
                    </td>
                  </tr>
                </tbody>
              </table>
            </div>
          </div>
          
          <!-- Portfolio List (Optional) -->
          <div class="portfolio-list mt-4">
            <h5 class="mb-3">Your Portfolios</h5>
            <div v-for="portfolio in portfolios" :key="portfolio.id" class="portfolio-item mb-3 p-3 border border-secondary rounded">
              <h5>{{ portfolio.name }}</h5>
              <p>Created: {{ formatDate(portfolio.createdAt) }}</p>
              <p>Total Value: {{ formatCurrency(calculatePortfolioValue(portfolio.assets), currency) }}</p>
              <div class="d-flex justify-content-end">
                <router-link :to="`/app/portfolio/${portfolio.id}`" class="btn btn-outline-light btn-sm">View Details</router-link>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script>
import { defineComponent, ref, computed, onMounted } from 'vue';
import { useStore } from 'vuex';
import { formatCurrency, formatCurrencyAbbreviated, calculatePortfolioValue } from '../../utils/app-utils.js';
import { Line } from 'vue-chartjs';
import { Chart as ChartJS, CategoryScale, LinearScale, PointElement, LineElement, Title, Tooltip, Legend } from 'chart.js';

// Register Chart.js components
ChartJS.register(CategoryScale, LinearScale, PointElement, LineElement, Title, Tooltip, Legend);

/* eslint-disable */
export default defineComponent({
  name: 'DashboardPanel',
  components: {
    Line
  },
  setup() {
    const store = useStore();
    
    // Currency setting (default to USD)
    const currency = ref('USD');
    
    // Get portfolios from store
    const portfolios = computed(() => store.getters.getPortfolios);
    const activePortfolio = computed(() => store.getters.getActivePortfolio || portfolios.value[0]);
    
    // Sample transaction data
    const recentTransactions = ref([
      {
        date: new Date(2024, 2, 28),
        type: 'Receive',
        asset: 'BTC',
        amount: 0.05,
        status: 'Completed'
      },
      {
        date: new Date(2024, 2, 27),
        type: 'Send',
        asset: 'ETH',
        amount: 1.2,
        status: 'Completed'
      },
      {
        date: new Date(2024, 2, 25),
        type: 'Trade',
        asset: 'BTC → ETH',
        amount: 0.03,
        status: 'Completed'
      },
      {
        date: new Date(2024, 2, 22),
        type: 'Receive',
        asset: 'USDC',
        amount: 500,
        status: 'Completed'
      },
      {
        date: new Date(2024, 2, 20),
        type: 'Send',
        asset: 'BTC',
        amount: 0.01,
        status: 'Pending'
      }
    ]);

    // Chart options
    const chartOptions = {
      responsive: true,
      maintainAspectRatio: false,
      plugins: {
        legend: {
          display: false
        },
        tooltip: {
          backgroundColor: 'rgba(0, 0, 0, 0.7)',
          titleColor: '#fff',
          bodyColor: '#fff',
          borderColor: '#8b6914',
          borderWidth: 1,
          padding: 10,
          displayColors: false,
          callbacks: {
            label: function(context) {
              return formatCurrency(context.raw, currency.value);
            }
          }
        }
      },
      scales: {
        x: {
          grid: {
            color: 'rgba(255, 255, 255, 0.03)' // Much fainter grid lines
          },
          ticks: {
            color: '#ccc'
          }
        },
        y: {
          grid: {
            color: 'rgba(255, 255, 255, 0.03)' // Much fainter grid lines
          },
          ticks: {
            color: '#ccc',
            maxTicksLimit: 5, // Reduce number of Y-axis ticks
            callback: function(value) {
              return formatCurrency(value, currency.value);
            }
          }
        }
      }
    };
    
    // Time range options
    const timeRanges = ref([
      { label: 'Default', value: 'default' },
      { label: '1h', value: '1h' },
      { label: '1d', value: '1d' },
      { label: '7d', value: '7d' },
      { label: '1y', value: '1y' },
      { label: '5y', value: '5y' }
    ]);
    
    const selectedTimeRange = ref('default');
    
    // Sample data for different time ranges
    const timeRangeData = {
      'default': [30000, 32000, 35000, 34000, 36000, 40000, 42000, 45000, 47000, 48000, 52000, 60000],
      '1h': [59000, 59200, 59400, 59100, 59300, 59500, 59700, 59600, 59800, 59900, 60000, 60100],
      '1d': [58000, 58500, 59000, 58800, 59200, 59500, 59300, 59600, 59800, 59700, 59900, 60000],
      '7d': [55000, 56000, 55500, 56500, 57000, 56800, 57500, 58000, 58500, 59000, 59500, 60000],
      '1y': [40000, 42000, 41000, 43000, 45000, 47000, 46000, 48000, 50000, 52000, 55000, 60000],
      '5y': [10000, 15000, 20000, 25000, 30000, 35000, 40000, 45000, 50000, 55000, 58000, 60000]
    };
    
    // Time range labels
    const timeRangeLabels = {
      'default': ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'],
      '1h': ['5m', '10m', '15m', '20m', '25m', '30m', '35m', '40m', '45m', '50m', '55m', '60m'],
      '1d': ['2h', '4h', '6h', '8h', '10h', '12h', '14h', '16h', '18h', '20h', '22h', '24h'],
      '7d': ['Day 1', 'Day 2', 'Day 3', 'Day 4', 'Day 5', 'Day 6', 'Day 7', 'Day 8', 'Day 9', 'Day 10', 'Day 11', 'Day 12'],
      '1y': ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'],
      '5y': ['2020', '2021', '2022', '2023', '2024', '2025', '2026', '2027', '2028', '2029', '2030', '2031']
    };
    
    // Set time range
    const setTimeRange = (range) => {
      selectedTimeRange.value = range;
      // In a real app, this would fetch data for the selected time range
      console.log(`Setting time range to ${range}`);
    };
    
    // Update chart data based on selected time range
    const chartData = computed(() => ({
      labels: timeRangeLabels[selectedTimeRange.value],
      datasets: [
        {
          label: 'Portfolio Value',
          data: timeRangeData[selectedTimeRange.value],
          borderColor: '#8b6914',
          backgroundColor: 'rgba(139, 105, 20, 0.1)',
          tension: 0.4,
          borderWidth: 2,
          pointRadius: 3,
          pointBackgroundColor: '#8b6914',
          fill: true
        }
      ]
    }));
    
    // Create new portfolio
    const createNewPortfolio = () => {
      // In a real app, this would open a modal or navigate to a creation page
      const newId = (Math.max(...portfolios.value.map(p => parseInt(p.id))) + 1).toString();
      const newPortfolio = {
        id: newId,
        name: `New Portfolio ${newId}`,
        createdAt: new Date(),
        assets: []
      };
      store.commit('addPortfolio', newPortfolio);
      store.commit('setActivePortfolio', newPortfolio);
    };

    const formatDate = (date) => {
      if (!date) return 'N/A';
      return date.toLocaleDateString('en-US', {
        year: 'numeric',
        month: 'short',
        day: 'numeric'
      });
    };
    
    // Refresh dashboard data
    const refreshDashboard = () => {
      // In a real app, this would fetch updated data from the API
      console.log('Refreshing dashboard data...');
      // Example: re-fetch portfolios data
      // store.dispatch('fetchPortfolios');
      // You could also show a loading indicator or toast notification here
    };
    
    // Helper functions for styling
    const getTransactionTypeClass = (type) => {
      switch (type) {
        case 'Receive':
          return 'text-success';
        case 'Send':
          return 'text-primary';
        case 'Trade':
          return 'text-warning';
        default:
          return '';
      }
    };
    
    const getStatusBadgeClass = (status) => {
      switch (status) {
        case 'Completed':
          return 'badge bg-success';
        case 'Pending':
          return 'badge bg-warning text-dark';
        case 'Failed':
          return 'badge bg-danger';
        default:
          return 'badge bg-secondary';
      }
    };
    
    onMounted(() => {
      // Set active portfolio if not already set
      if (!store.getters.getActivePortfolio && portfolios.value.length > 0) {
        store.commit('setActivePortfolio', portfolios.value[0]);
      }
    });

    return {
      refreshDashboard,
      
      // Currency
      currency,
      
      // Portfolio data
      portfolios,
      activePortfolio,
      createNewPortfolio,
      
      // Transactions
      recentTransactions,
      getTransactionTypeClass,
      getStatusBadgeClass,
      
      // Chart
      chartData,
      chartOptions,
      timeRanges,
      selectedTimeRange,
      setTimeRange,
      
      // Utility functions
      formatDate,
      formatCurrency,
      formatCurrencyAbbreviated,
      calculatePortfolioValue
    };
  }
});
</script>

<style scoped>
/* Dashboard header styles */
.dashboard-header {
  margin-bottom: 1rem;
}

.refresh-btn {
  padding-top: 0.25rem;
  padding-bottom: 0.25rem;
  line-height: 1;
}

/* Dashboard main section */
.dashboard-main {
  margin-bottom: 2rem;
}

.balance-section, .chart-section {
  height: 100%;
  background-color: rgba(0, 0, 0, 0.2);
}

.chart-container {
  width: 100%;
  height: 100%;
  min-height: 220px;
  padding-bottom: 25px;
}

/* Transaction table styles */
.table-dark {
  background-color: rgba(0, 0, 0, 0.2);
  color: #fff;
}

.table-dark thead th {
  border-color: #444;
  background-color: rgba(0, 0, 0, 0.3);
}

.table-dark tbody tr:hover {
  background-color: rgba(255, 255, 255, 0.05);
}

/* Portfolio item styles */
.portfolio-item {
  background-color: rgba(0, 0, 0, 0.2);
  transition: background-color 0.2s;
}

.portfolio-item:hover {
  background-color: rgba(30, 30, 30, 0.5);
}

.asset-allocation-label, .gainers-losers-label {
  font-size: 0.85rem;
  color: #999;
  margin-bottom: 8px;
  text-transform: uppercase;
  letter-spacing: 0.5px;
  text-align: center;
  padding-bottom: 10px;
}

.losers-label {
  margin-bottom: -5px;
}

.allocation-item {
  display: flex;
  flex-direction: column;
  margin-bottom: -2px;
}

.allocation-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  font-size: 0.9rem;
}

.allocation-name {
  font-weight: 500;
  min-width: 35px;
  font-size: 0.9rem;
}

.allocation-value {
  font-weight: 600;
  color: #fff;
}

.allocation-value.positive {
  color: #00cc00;
}

.allocation-percentage {
  font-weight: 600;
  color: #fff;
  min-width: 35px;
  text-align: right;
}

.allocation-bar-container {
  width: 100%;
  height: 4px;
  background-color: rgba(255, 255, 255, 0.1);
  border-radius: 2px;
  overflow: hidden;
}

.allocation-bar {
  height: 100%;
  border-radius: 2px;
}

/* Gainers/Losers styles */
.gainers-section, .losers-section {
  margin-bottom: 2px;
}

.market-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 2px;
  font-size: .9rem;
}

.market-name {
  font-weight: 500;
}

.market-value {
  font-weight: 600;
  display: flex;
  align-items: center;
}

.market-value.positive {
  color: #00cc00;
}

.market-value.negative {
  color: #F44336;
}

.triangle {
  margin-right: 4px;
  font-size: 0.8rem;
}

/* Time range buttons */
.time-range-buttons {
  display: flex;
  gap: 5px;
}

.time-range-btn {
  background-color: #121214;
  color: #999;
  border: none;
}

.time-range-btn:hover {
  background-color: #444444;
}

.time-range-btn.active {
  background-color: #8b6914;
  color: white;
}

/* Key Metrics Summary */
.key-metrics-summary {
  background-color: rgba(0, 0, 0, 0.15);
  border-radius: 4px;
  padding: 6px 10px;
  margin-bottom: 0;
}

.trade-button {
  margin-bottom: 5px;
}

.metric-item {
  text-align: center;
  flex: 1;
}

.metric-label {
  font-size: 0.7rem;
  color: #999;
  text-transform: uppercase;
  letter-spacing: 0.5px;
  margin-bottom: 2px;
}

.metric-value {
  font-size: 0.9rem;
  font-weight: 600;
  color: #fff;
}

.metric-value.positive {
  color: #00cc00;
}

/* Transaction buttons styles */
.transaction-buttons {
  margin-top: -10px; /* Changed from -20px to add 10px of padding to the top */
}

.send-button, .receive-button {
  position: relative;
  width: 50%;
  transition: all 0.2s ease;
  margin-bottom: -5px;
}

.send-button {
  color: #FFD700; /* Brighter gold color */
  background-color: #500000;
}

.receive-button {
  color: #FFFFFF; /* Pure white color */
  background-color: #006400;
}

.send-button:hover {
  background-color: #700000;
  transform: translateY(-2px);
  box-shadow: 0 4px 8px rgba(0, 0, 0, 0.3);
}

.receive-button:hover {
  background-color: #008000;
  transform: translateY(-2px);
  box-shadow: 0 4px 8px rgba(0, 0, 0, 0.3);
}

.button-text {
  font-size: 1.1rem;
  position: relative;
  z-index: 1;
}

.button-icon {
  position: absolute;
  top: 50%;
  transform: translateY(-50%);
}

.send-button .button-icon {
  left: calc(50% - 45px);
}

.receive-button .button-icon {
  left: calc(50% - 55px);
}
</style>
