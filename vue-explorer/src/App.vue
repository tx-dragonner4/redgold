<template>
  <div id="app">
    <!-- <img alt="Vue logo" src="./assets/logo.png"> -->
    <div class="header-container" v-if="!isAppRoute">
      <AppHeader />
    </div>
    <div class="websocket-status-container" v-if="!isAppRoute">
      <WebSocketStatus />
    </div>
    <router-view></router-view>
  </div>
</template>

<script>
import AppHeader from './components/AppHeader.vue';
import WebSocketStatus from './components/WebSocketStatus.vue';
// import store from './store'; // Import the store

export default {
  name: 'App',
  components: {
    AppHeader,
    WebSocketStatus,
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
  overflow-y: auto; /* Allow vertical scrollbar */
}

body {
  color: $body-color;
  margin: 0; /* Remove default margin */
  height: 100%; /* Changed from min-height to fixed height */
  display: flex; /* Use flexbox layout */
  flex-direction: column; /* Arrange elements in a column */
  overflow-x: hidden; /* Prevent horizontal scrollbar */
  overflow-y: auto; /* Allow vertical scrollbar */
  background-color: $body-bg; /* Ensure body has the same background color */
}

#app {
  font-family: Avenir, Helvetica, Arial, sans-serif;
  -webkit-font-smoothing: antialiased;
  -moz-osx-font-smoothing: grayscale;
  flex-grow: 1; /* Grow to fill the remaining vertical space */
  background-color: $body-bg;
  color: $body-color;
  height: 100%; /* Ensure app takes full height */
  overflow-y: auto; /* Allow vertical scrollbar */
  overflow-x: hidden; /* Prevent horizontal scrollbar */
}

.header-container {
  margin-top: 0; /* Remove top margin to make it start at the top */
}

.websocket-status-container {
  position: fixed;
  bottom: 10px;
  right: 10px;
  z-index: 1000;
  width: 250px;
}

a {
  color: #ADD8E6;
}

a:hover {
  background-color: $medium-grey;
}

/* Additional scrollbar styles specifically for app routes */
[class*="app-"] ::-webkit-scrollbar,
.main-content::-webkit-scrollbar,
.sidebar::-webkit-scrollbar {
  width: 8px;
  height: 8px;
}

[class*="app-"] ::-webkit-scrollbar-track,
.main-content::-webkit-scrollbar-track,
.sidebar::-webkit-scrollbar-track {
  background: #121212;
  border-radius: 4px;
}

[class*="app-"] ::-webkit-scrollbar-thumb,
.main-content::-webkit-scrollbar-thumb,
.sidebar::-webkit-scrollbar-thumb {
  background: #333;
  border-radius: 4px;
}

[class*="app-"] ::-webkit-scrollbar-thumb:hover,
.main-content::-webkit-scrollbar-thumb:hover,
.sidebar::-webkit-scrollbar-thumb:hover {
  background: #444;
}

</style>
