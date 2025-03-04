<template>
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
</template>

<script>
import { defineComponent } from 'vue';

export default defineComponent({
  name: 'DashboardHeader',
  emits: ['refresh'],
  setup(props, { emit }) {
    const refreshDashboard = () => {
      emit('refresh');
    };

    return {
      refreshDashboard
    };
  }
});
</script>

<style scoped>
.dashboard-header {
  margin-bottom: 1rem;
}

.refresh-btn {
  padding-top: 0.25rem;
  padding-bottom: 0.25rem;
  line-height: 1;
}
</style>
