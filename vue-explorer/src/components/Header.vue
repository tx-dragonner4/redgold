<template>
  <div class="container-fluid header-container">
    <nav class="navbar custom-navbar py-1">
      <div class="navbar-container">
        <a class="navbar-brand brand" href="/">
          <img :src="require('@/assets/logo.png')" alt="Logo" class="logo">
          Redgold Explorer
        </a>
        <a class="navbar-brand brand" href="https://redgold.io">
          Website
        </a>
        <a class="navbar-brand brand" href="https://dev.docs.redgold.io">
          Docs
        </a>
        <a class="navbar-brand brand" href="https://discord.gg/86fzxJg8ce">
          Discord
        </a>
        <a class="navbar-brand brand" href="/parties">
          Parties
        </a>
        <a class="navbar-brand brand" href="/faucet" v-if="!isMainnet">
          Faucet
        </a>
        <a class="navbar-brand brand" href="https://grafana.redgold.io/d/pj3zzDu4z/redgold?orgId=1&from=now-30m&to=now">
          Grafana
        </a>
        <a class="navbar-brand brand" href="https://blog.redgold.io">
          Blog
        </a>
        <div class="navbar-right-links">
          <a class="navbar-brand brand" href="https://dev.explorer.redgold.io">
            Dev
          </a>
          <a class="navbar-brand brand" href="https://staging.explorer.redgold.io">
            Staging
          </a>
          <a class="navbar-brand brand" href="https://test.explorer.redgold.io">
            Test
          </a>
          <a class="navbar-brand brand" href="https://explorer.redgold.io">
            Main
          </a>
        </div>

      </div>

      <!-- Navbar items -->
<!--      <ul class="navbar-nav ml-auto">-->
<!--        <li class="nav-item">-->
<!--          <h6 class="nav-link">Home</h6>-->
<!--        </li>-->
<!--      </ul>-->
    </nav>
    <div class="row no-gutters mt-0 mb-0">
      <!-- Buffer div -->
      <div class="col-1"></div>

      <!-- Main content div -->
      <div class="col-10">

        <div class="hash-container py-0">
          <div>Top Party: {{ topPartyKey ? '' : 'loading...' }}</div>
          <HashLink v-if="topPartyKey !== ''" :data="topPartyKey" :shorten=false />
<!--          <div>{{ rgdBtcStr }} RDG/BTC</div>-->
<!--          <div>${{ usdRdgStr }} USD/RDG</div>-->
          <div>${{ usdBtcStr }} USD/BTC</div>
          <div>${{ usdEthStr }} USD/ETH</div>
        </div>



        <!-- Search bar -->
        <div class="search-bar py-1">
          <h6 class="text-light mb-1">Enter hash search query:</h6>
          <form class="d-flex align-items-center" :action="'/hash/' + searchValue" method="get">
<!--            <label for="inline-form-input-name" class="sr-only">Search</label>-->
            <input v-model="searchValue" id="inline-form-input-name" class="form-control mr-2 search-input" type="text" placeholder="Query hash...">
            <button type="submit" class="btn btn-primary">Submit</button>
          </form>
        </div>
      </div>
    </div>

  </div>
</template>

<script>
import fetchHashInfo from "@/components/mixins/fetchHashInfo";
import HashLink from "@/components/util/HashLink.vue";

export default {
  name: 'HeaderBox',
  components: {
    HashLink,
  },
  data() {
    return {
      searchValue: '',
      topPartyKey: '',
      rgdBtc: 600.012312,
      rgdBtcStr: '600.012312',
      usdRdg: 100.012312,
      usdRdgStr: '100.012',
      usdEth: 3000.3210,
      usdBtcStr: '60000.32',
      usdEthStr: '3000.32'
    };
  },
  mixins: [fetchHashInfo],
  computed: {
    isMainnet() {
      const hostname = window.location.hostname;
      return hostname.includes("explorer.redgold.io")
    }
  },
  methods: {
    handleSubmit() {
      this.$router.push(`/hash/${this.searchValue}`);
    }
  },
  async created() {
    this.usdBtc = await this.btcUsdPrice();
    this.usdEth = await this.ethUsdPrice();
    // Commit the value to the store
    this.$store.commit('setBtcExchangeRate', this.usdBtc);
    this.$store.commit('setEthExchangeRate', this.usdEth);

    console.log(this.usdBtc);
    this.usdBtcStr = this.usdBtc.toFixed(2);
    this.usdEthStr = this.usdEth.toFixed(2);
    let swapInfo = await this.fetchSwapInfo();
    if (swapInfo != null) {
      this.topPartyKey = swapInfo['public_key'];
      if ('Bitcoin' in swapInfo.central_prices) {
        this.usdRdg = swapInfo.central_prices['Bitcoin'].min_ask_estimated
        this.rgdBtc = swapInfo.central_prices['Bitcoin'].min_ask
        this.rgdBtcStr = this.rgdBtc.toFixed(2);
        this.usdRdgStr = this.usdRdg.toFixed(2);
      }
    }
  }
}
</script>

<style scoped>
.header-container {
  padding-bottom: 0;
  padding-top: 0;
}

.custom-navbar {
  background-color: #000;
  min-height: auto;
  padding: 0.5rem 0; /* Increased padding for more whitespace */
}

.logo {
  height: 40px; /* Increased from 35px */
  width: 40px; /* Increased from 35px */
  margin-right: 12px; /* Increased from 10px */
}

.custom-navbar .brand {
  color: #fff;
  user-select: none;
  text-decoration: none;
}

.custom-navbar .brand:hover {
  background-color: #000;
  color: #fff;
}

.search-bar {
  background-color: #000;
  padding: 0.25rem;
  margin-bottom: 0;
  margin-top: 0;
  border-radius: 0.3rem;
}

.search-input,
.search-input:focus {
  box-sizing: border-box;
  min-width: 600px;
  max-width: 600px;
  background-color: #191a19;
  color: #fff;
}
.search-input::placeholder {
  color: #ccc;
}


.hash-container {
  display: flex;
  align-items: center;
  gap: 10px; /* Set the gap you want */
  margin-bottom: 0.25rem;
}

/* Ensure the navbar container is using flexbox */
.navbar-container {
  display: flex;
  justify-content: space-between;
  align-items: center;
  width: 100%; /* Make sure the container spans the full width */
  padding: 0 10px; /* Added horizontal padding for more space */
}

/* Align the right links to the far right */
.navbar-right-links {
  margin-left: auto; /* This will push the .navbar-right-links to the right */
  display: flex;
  align-items: center;
  gap: 10px;
}

.navbar-brand {
  margin-right: 10px; /* Increased from 7px */
  margin-left: 10px; /* Increased from 7px */
  padding-top: 0.375rem; /* Increased from 0.25rem */
  padding-bottom: 0.375rem; /* Increased from 0.25rem */
}

</style>
