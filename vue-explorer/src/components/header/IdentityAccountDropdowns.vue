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
import { defineComponent, computed, ref } from 'vue';
import FilterableDropdown from '../common/FilterableDropdown.vue';

export default defineComponent({
  name: 'IdentityAccountDropdowns',
  components: {
    FilterableDropdown
  },
  setup() {
    // Identity dropdown data
    const activeIdentity = ref(null); // Start with no identity selected
    const identities = ref([
      { id: 1, name: 'personal' },
      { id: 2, name: 'business' },
      { id: 3, name: 'anon' },
      { id: 4, name: 'secret identity' },
    ]);
    
    // Account mappings - each identity has its own set of accounts with comedic names
    const identityAccountMap = ref({
      // John Q Cryptobro's accounts (crypto enthusiast themed)
      1: [
        { id: 1, name: 'cold wallet' },
        { id: 2, name: 'hot wallet' },
        { id: 3, name: 'dao keys' },
        { id: 4, name: 'test account' }
      ],
      // Business accounts (corporate humor)
      2: [
        { id: 1, name: 'treasury multisig' },
        { id: 2, name: 'payroll hot wallet' },
        { id: 3, name: 'slush fund' },
      ],
      // Anon accounts (privacy themed)
      3: [
        { id: 1, name: 'linux isos' },
        { id: 2, name: 'wikileaks donations' },
        { id: 3, name: 'Incognito Stash' },
        { id: 4, name: 'Plausible Deniability Fund' }
      ],
      // Secret identity accounts
      4: [
        { id: 1, name: 'payoffs' },
        { id: 2, name: 'anonymous vps' },
        { id: 3, name: 'account2' },
        { id: 4, name: 'unsorted' }
      ],
    });
    
    // Active account
    const activeAccount = ref(null);
    
    // Identity dropdown handlers
    const handleIdentitySelect = (identity) => {
      console.log('Selected identity:', identity);
      // Reset active account when changing identity
      activeAccount.value = null;
      // Here you would implement the logic to switch to the selected identity
      // For example, you might update the store or make an API call
    };
    
    const handleIdentityClear = () => {
      console.log('Clearing selected identity');
      // Reset active account when clearing identity
      activeAccount.value = null;
      // Here you would implement any additional logic needed when clearing the identity
    };
    
    // Get all accounts from all identities
    const getAllAccounts = () => {
      const allAccounts = [];
      Object.keys(identityAccountMap.value).forEach(identityId => {
        // Add identity name to each account for better context
        const identityName = identities.value.find(i => i.id === parseInt(identityId))?.name || 'Unknown';
        identityAccountMap.value[identityId].forEach(account => {
          allAccounts.push({
            ...account,
            identityName,
            displayName: `${account.name} (${identityName})`
          });
        });
      });
      return allAccounts;
    };
    
    // Get accounts for the currently selected identity or all accounts if no identity selected
    const currentIdentityAccounts = computed(() => {
      if (!activeIdentity.value) {
        return getAllAccounts();
      }
      return identityAccountMap.value[activeIdentity.value.id] || [];
    });
    
    // Account dropdown handlers
    const handleAccountSelect = (account) => {
      console.log('Selected account:', account);
      // Here you would implement the logic to switch to the selected account
      // For example, you might update the store or make an API call
    };
    
    const handleAccountClear = () => {
      console.log('Clearing selected account');
      // Here you would implement any additional logic needed when clearing the account
    };
    
    // Handle create new identity request
    const handleCreateNewIdentity = (label) => {
      console.log(`Creating new ${label}`);
      // Here you would implement the logic to create a new identity
      // For example, you might show a modal or navigate to a creation page
    };
    
    // Handle create new account request
    const handleCreateNewAccount = (label) => {
      console.log(`Creating new ${label}`);
      // Here you would implement the logic to create a new account
      // For example, you might show a modal or navigate to a creation page
    };
    
    // Function to get the display name for an account
    const getAccountDisplayName = (account) => {
      if (account.displayName) {
        return account.displayName;
      }
      return account.name;
    };
    
    // Function to determine if an account is the active account
    const isActiveAccount = (account, selectedAccount) => {
      if (!selectedAccount) return false;
      
      if (activeIdentity.value) {
        // If an identity is selected, check if the account belongs to that identity and has the same ID
        return account.id === selectedAccount.id && 
               (!account.identityName || // Handle accounts without identityName property
                account.identityName === activeIdentity.value.name);
      } else {
        // If no identity is selected, we need to check if this is exactly the same account object
        // We can compare by checking both id and identityName (if available)
        return account.id === selectedAccount.id && 
               ((!account.identityName && !selectedAccount.identityName) || 
                (account.identityName === selectedAccount.identityName));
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
