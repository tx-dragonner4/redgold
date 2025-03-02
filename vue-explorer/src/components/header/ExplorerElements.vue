<template>
  <div>
    <!-- Top Party and Crypto Prices -->
    <div class="hash-container">
      <div>Top Party: {{ topPartyKey ? '' : 'loading...' }}</div>
      <div v-if="topPartyKey !== ''">{{ topPartyKey }}</div>
      <div>${{ usdBtcStr }} USD/BTC</div>
      <div>${{ usdEthStr }} USD/ETH</div>
    </div>
    
    <!-- Search bar -->
    <div class="search-bar-container">
      <div class="search-bar">
        <h6 class="text-light mb-1">Enter hash search query:</h6>
        <form class="d-flex align-items-center" :action="'/hash/' + searchValue" method="get">
          <input v-model="searchValue" id="inline-form-input-name" class="form-control mr-2 search-input" type="text" placeholder="Query hash...">
          <button type="submit" class="btn btn-primary">Submit</button>
        </form>
      </div>
    </div>
  </div>
</template>

<script>
import { defineComponent, ref, onMounted } from 'vue';
import { useStore } from 'vuex';

export default defineComponent({
  name: 'ExplorerElements',
  setup() {
    const store = useStore();
    const searchValue = ref('');
    const topPartyKey = ref('');
    const usdBtc = ref(60000.32);
    const usdBtcStr = ref('60000.32');
    const usdEth = ref(3000.32);
    const usdEthStr = ref('3000.32');
    
    onMounted(() => {
      // Set default values for now
      usdBtcStr.value = usdBtc.value.toFixed(2);
      usdEthStr.value = usdEth.value.toFixed(2);
      
      // Store the values
      store.commit('setBtcExchangeRate', usdBtc.value);
      store.commit('setEthExchangeRate', usdEth.value);
    });

    return {
      searchValue,
      topPartyKey,
      usdBtc,
      usdBtcStr,
      usdEth,
      usdEthStr
    };
  }
});
</script>

<style scoped>
/* Hash container styling */
.hash-container {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 0.3rem 1.5rem;
  background-color: #000;
  width: 100%;
  margin: 0; /* Remove any margin */
  box-sizing: border-box;
  border-top: none;
  border-bottom: none;
}

/* Search bar styling */
.search-bar-container {
  background-color: #000;
  width: 100%;
  margin: 0; /* Remove any margin */
  box-sizing: border-box;
  border-top: none;
  border-bottom: none;
}

/* Ensure all child containers don't add extra space */
.hash-container, .search-bar-container {
  padding-top: 0.3rem;
  padding-bottom: 0.3rem;
  /* Force box-sizing */
  box-sizing: border-box;
}

.search-bar {
  background-color: #000;
  padding: 0.2rem;
  margin-bottom: 0;
  margin-top: 0;
  border-radius: 0.3rem;
  max-width: 800px;
  margin: 0 auto;
  box-sizing: border-box;
  border: none;
}

.search-bar h6 {
  font-size: 1.1rem;
  margin-bottom: 0.5rem;
}

.search-input,
.search-input:focus {
  box-sizing: border-box;
  min-width: 600px;
  max-width: 600px;
  background-color: #191a19;
  color: #fff;
  font-size: 1rem;
  padding: 0.5rem 0.8rem;
  margin: 0;
  border: 1px solid #333;
}

.search-input::placeholder {
  color: #ccc;
}

.btn-primary {
  background-color: #007bff;
  border-color: #007bff;
  color: white;
  padding: 0.5rem 1rem;
  font-size: 1rem;
  line-height: 1.5;
  border-radius: 0.25rem;
  cursor: pointer;
}

.btn-primary:hover {
  background-color: #0069d9;
  border-color: #0062cc;
}

.d-flex {
  display: flex;
}

.align-items-center {
  align-items: center;
}

.mr-2 {
  margin-right: 0.5rem;
}
</style>
