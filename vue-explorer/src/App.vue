<template>
  <div id="app">
    <!-- <img alt="Vue logo" src="./assets/logo.png"> -->
    <div class="header-container" v-if="!isAppRoute">
      <HeaderBox />
    </div>
    <router-view></router-view>
  </div>
</template>

<script>
import HeaderBox from './components/Header.vue';
// import store from './store'; // Import the store

export default {
  name: 'App',
  components: {
    HeaderBox,
  },
  computed: {
    isAppRoute() {
      return this.$route.path.startsWith('/app');
    }
  },
  watch: {
    $route() {
      this.updateTitle();
    }
  },
  methods: {
    updateTitle() {
      if (this.$route.path.startsWith('/app')) {
        document.title = 'Redgold App';
      } else {
        document.title = 'Redgold Explorer';
      }
    }
  },
  mounted() {
    this.updateTitle();
  }
}
</script>

<style lang="scss">
$body-bg: #000;
$body-color: #fff;
$medium-grey: #191a19;

// Apply styles to the HTML page
html {
  background-color: $body-bg;
  height: 100%; /* Set the HTML height to 100% */
  overflow-x: hidden; /* Prevent horizontal scrollbar */
}

body {
  color: $body-color;
  margin: 0; /* Remove default margin */
  height: 100%; /* Changed from min-height to fixed height */
  display: flex; /* Use flexbox layout */
  flex-direction: column; /* Arrange elements in a column */
  overflow-x: hidden; /* Prevent horizontal scrollbar */
}

#app {
  font-family: Avenir, Helvetica, Arial, sans-serif;
  -webkit-font-smoothing: antialiased;
  -moz-osx-font-smoothing: grayscale;
  flex-grow: 1; /* Grow to fill the remaining vertical space */
  background-color: $body-bg;
  color: $body-color;
  height: 100%; /* Ensure app takes full height */
  overflow: hidden; /* Prevent scrollbars */
}

.header-container {
  margin-top: 0; /* Remove top margin to make it start at the top */
}

a {
  color: #ADD8E6;
}

a:hover {
  background-color: $medium-grey;
}

</style>
