<template>
  <div class="app-header">
    <div class="top-header">
      <div class="left-section">
        <router-link :to="router.currentRoute.value.path.startsWith('/app') ? '/app' : '/'" class="logo">
          <img :src="require('@/assets/logo.png')" alt="Logo" class="logo-img">
          <h3>Redgold</h3>
        </router-link>
      </div>
    </div>
  </div>
</template>

<script>
import { defineComponent } from 'vue';
import { useRouter } from 'vue-router';

export default defineComponent({
  name: 'AppMobileHeader',
  setup() {
    const router = useRouter();
    return {
      router
    };
  }
});
</script>

<style scoped>
.app-header {
  background-color: #121212;
  border-bottom: 1px solid #333;
  display: flex;
  flex-direction: column;
  position: relative;
  height: auto;
  overflow: visible;
  margin-bottom: 0;
  padding-top: 0;
  padding-bottom: 0;
}

.top-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 0 1.5rem;
  height: 60px;
  position: relative;
  min-height: 60px;
  box-sizing: border-box;
  margin: 0;
  border-bottom: none;
}

.left-section {
  display: flex;
  align-items: center;
  justify-content: flex-start;
  height: 100%;
  padding: 0;
  box-sizing: border-box;
}

.logo {
  display: flex;
  align-items: center;
  text-decoration: none;
  color: white;
  height: 100%;
  margin-right: 1rem;
  padding: 0;
  margin-top: 10px;
}

.logo:hover {
  color: #ADD8E6;
  background-color: transparent;
}

.logo-img {
  height: 45px;
  width: 45px;
  margin-right: 10px;
}

.logo h3 {
  margin: 0;
  font-size: 1.8rem;
  line-height: 1;
  font-weight: 600;
}
</style>