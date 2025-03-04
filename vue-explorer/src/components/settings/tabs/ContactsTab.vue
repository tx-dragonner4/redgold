<template>
  <div>
    <div class="d-flex justify-content-between align-items-center mb-3">
      <h4>Contacts</h4>
      <button class="btn btn-sm btn-success" @click="$emit('show-add-contact-modal')">
        Add Contact
      </button>
    </div>
    
    <div v-if="!contacts.length" class="alert alert-secondary">
      No contacts. Add a contact to get started.
    </div>
    
    <div v-else class="contact-list">
      <div v-for="(contact, index) in contacts" :key="index" class="contact-item p-3 mb-2 border border-secondary rounded">
        <div class="d-flex justify-content-between">
          <div>
            <h5>{{ contact.name }}</h5>
            <div v-if="contact.peer_id" class="text-muted">Peer ID: {{ contact.peer_id }}</div>
          </div>
          <div>
            <button class="btn btn-sm btn-danger" @click="$emit('remove-contact', index)">
              Remove
            </button>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script>
import { defineComponent } from 'vue';

export default defineComponent({
  name: 'ContactsTab',
  props: {
    contacts: {
      type: Array,
      required: true
    }
  },
  emits: ['show-add-contact-modal', 'remove-contact']
});
</script>

<style scoped>
.contact-item {
  background-color: #1e1e1e;
  transition: background-color 0.2s;
}

.contact-item:hover {
  background-color: #2c2c2c;
}
</style>
