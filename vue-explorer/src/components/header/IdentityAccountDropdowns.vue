<template>
  <div class="dropdowns-container header-font-size">
    <!-- Identity Dropdown -->
    <FilterableDropdown
      id="identityDropdown"
      label="Identity"
      dropdownClass="identity-dropdown"
      menuClass="identity-dropdown-menu"
      searchPlaceholder="Filter identities..."
      clearButtonTitle="Clear selected identity"
      v-model="activeIdentity"
      :items="identities"
      @select="handleIdentitySelect"
      @clear="handleIdentityClear"
      @create-new="handleCreateNewIdentity"
    >
      <template #icon>
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <path d="M20 21v-2a4 4 0 0 0-4-4H8a4 4 0 0 0-4 4v2"></path>
          <circle cx="12" cy="7" r="4"></circle>
        </svg>
      </template>
    </FilterableDropdown>
    
    <!-- Account Dropdown -->
    <FilterableDropdown
      id="accountDropdown"
      label="Account"
      dropdownClass="account-dropdown"
      menuClass="account-dropdown-menu"
      searchPlaceholder="Filter accounts..."
      clearButtonTitle="Clear selected account"
      v-model="activeAccount"
      :items="currentIdentityAccounts"
      :displayName="getAccountDisplayName"
      :isActive="isActiveAccount"
      @select="handleAccountSelect"
      @clear="handleAccountClear"
      @create-new="handleCreateNewAccount"
    >
      <template #icon>
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <path d="M12 2L2 7l10 5 10-5-10-5z"></path>
          <path d="M2 17l10 5 10-5"></path>
          <path d="M2 12l10 5 10-5"></path>
        </svg>
      </template>
    </FilterableDropdown>
  </div>
</template>

<script>
import { defineComponent, computed, ref, watch } from 'vue';
import { useStore } from 'vuex';
import FilterableDropdown from '../common/FilterableDropdown.vue';

export default defineComponent({
  name: 'IdentityAccountDropdowns',
  components: {
    FilterableDropdown
  },
  setup() {
    const store = useStore();
    
    // Use computed properties to access store state
    const activeIdentity = computed({
      get: () => store.getters.getActiveIdentity,
      set: (value) => store.commit('setActiveIdentity', value)
    });
    
    const identities = computed(() => store.getters.getIdentities);
    
    const activeAccount = computed({
      get: () => store.getters.getActiveAccount,
      set: (value) => store.commit('setActiveAccount', value)
    });
    
    // Identity dropdown handlers
    const handleIdentitySelect = (identity) => {
      console.log('Selected identity:', identity);
      // Use store mutation to update active identity
      store.commit('setActiveIdentity', identity);
    };
    
    const handleIdentityClear = () => {
      console.log('Clearing selected identity');
      // Use store mutation to clear active identity
      store.commit('setActiveIdentity', null);
    };
    
    // Get all accounts from all identities
    const getAllAccounts = () => {
      const allAccounts = [];
      const storeAccounts = store.getters.getAccounts;
      
      storeAccounts.forEach(account => {
        // Find the identity for this account
        const identity = identities.value.find(i => i.id === account.identityId);
        const identityName = identity ? identity.name : 'Unknown';
        
        allAccounts.push({
          ...account,
          identityName,
          displayName: `${account.name} (${identityName})`
        });
      });
      
      return allAccounts;
    };
    
    // Get accounts for the currently selected identity or all accounts if no identity selected
    const currentIdentityAccounts = computed(() => {
      if (!activeIdentity.value) {
        return getAllAccounts();
      }
      return store.getters.getAccountsByIdentity(activeIdentity.value.id);
    });
    
    // Account dropdown handlers
    const handleAccountSelect = (account) => {
      console.log('Selected account:', account);
      // Use store mutation to update active account
      store.commit('setActiveAccount', account);
    };
    
    const handleAccountClear = () => {
      console.log('Clearing selected account');
      // Use store mutation to clear active account
      store.commit('setActiveAccount', null);
    };
    
    // Handle create new identity request
    const handleCreateNewIdentity = (label) => {
      console.log(`Creating new ${label}`);
      // Generate a new ID (in a real app, this would come from the backend)
      const newId = String(identities.value.length + 1);
      const newIdentity = { id: newId, name: label };
      
      // Add the new identity to the store
      store.commit('addIdentity', newIdentity);
      
      // Set it as the active identity
      store.commit('setActiveIdentity', newIdentity);
    };
    
    // Handle create new account request
    const handleCreateNewAccount = (label) => {
      console.log(`Creating new ${label}`);
      
      if (!activeIdentity.value) {
        console.error('Cannot create account: No active identity selected');
        return;
      }
      
      // Generate a new ID (in a real app, this would come from the backend)
      const allAccounts = store.getters.getAccounts;
      const newId = String(allAccounts.length + 1);
      
      const newAccount = {
        id: newId,
        identityId: activeIdentity.value.id,
        name: label
      };
      
      // Add the new account to the store
      store.commit('addAccount', newAccount);
      
      // Set it as the active account
      store.commit('setActiveAccount', newAccount);
    };
    
    // Function to get the display name for an account
    const getAccountDisplayName = (account) => {
      if (account.displayName) {
        return account.displayName;
      }
      
      if (!activeIdentity.value) {
        // If no identity is selected, show identity name with account
        const identity = identities.value.find(i => i.id === account.identityId);
        const identityName = identity ? identity.name : 'Unknown';
        return `${account.name} (${identityName})`;
      }
      
      return account.name;
    };
    
    // Function to determine if an account is the active account
    const isActiveAccount = (account, selectedAccount) => {
      if (!selectedAccount) return false;
      
      if (activeIdentity.value) {
        // If an identity is selected, check if the account belongs to that identity and has the same ID
        return account.id === selectedAccount.id && 
               account.identityId === activeIdentity.value.id;
      } else {
        // If no identity is selected, just check the account ID
        return account.id === selectedAccount.id;
      }
    };

    return {
      activeIdentity,
      identities,
      handleIdentitySelect,
      handleIdentityClear,
      handleCreateNewIdentity,
      currentIdentityAccounts,
      handleAccountSelect,
      handleAccountClear,
      handleCreateNewAccount,
      activeAccount,
      getAccountDisplayName,
      isActiveAccount
    };
  }
});
</script>

<style scoped>
.dropdowns-container {
  display: flex;
  align-items: center;
  height: 100%;
  margin: 0;
  padding: 0;
  position: relative;
  top: 0;
  margin-top: 10px;
}

/* Additional styling specific to this component */
.identity-dropdown,
.account-dropdown {
  margin-top: 10px;
}

.identity-dropdown-menu,
.account-dropdown-menu {
  width: 280px;
}
</style>
