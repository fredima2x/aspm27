<script setup>
import { ref, watch } from "vue";
import { get_chat_members, remove_chat_member } from "../api/requests/chat_members.js";
import { BasicUser } from "../models/BasicUser.js";

const props = defineProps({
  chatId: String,
});

const members = ref([]);
const loading = ref(false);
const usernameInput = ref("");
const error = ref("");
const successMessage = ref("");

function loadMembers() {
  loading.value = true;
  error.value = "";
  successMessage.value = "";
  
  get_chat_members(props.chatId)
    .then(res => {
      if (res.raw.ok && Array.isArray(res.body)) {
        members.value = res.body.map(u => ({
          id: u.id,
          username: u.username,
          display_name: u.display_name || "",
          avatar_key: u.avatar_key,
          avatar_v: u.avatar_v
        }));
      } else if (res.raw.status === 401) {
        window.location.hash = "#/login";
      } else {
        members.value = [];
        error.value = "Failed to load chat members";
      }
    })
    .finally(() => { loading.value = false; });
}

function removeMember(userId) {
  if (confirm(`Remove ${members.value.find(m => String(m.id) === String(userId))?.username || 'this user'} from the chat?`)) {
    return remove_chat_member(props.chatId, userId)
      .then(res => {
        if (res.raw.ok) {
          successMessage.value = `Removed member successfully`;
          loadMembers();
        } else {
          error.value = "Failed to remove member";
        }
      })
      .catch(err => {
        error.value = err.message || "Error removing member";
      });
  } else {
    return;
  }
}

function addMember() {
  const normalized = usernameInput.value.trim();
  if (!normalized) {
    error.value = "Enter a username to add";
    return;
  }

  if (members.some(m => m.username === normalized)) {
    error.value = `User '${normalized}' is already in the chat`;
    return;
  }

  loadMembers();
}

function clearError() {
  error.value = "";
}

watch(() => props.chatId, () => { loadMembers(); }, { immediate: true });
</script>

<template>
  <div class="sidebarChatMembers">
    <header>
      <h3>{{ members.length > 0 ? "Manage Members" : "Member Management" }}</h3>
      <button type="button" @click="loadMembers" aria-label="Refresh members">
        Refresh
      </button>
    </header>

    <section class="add-member-section" v-if="members.length > 0">
      <form @submit.prevent="addMember">
        <input
          type="search"
          v-model="usernameInput"
          placeholder="Enter username to add..."
          aria-label="Search for user to add"
        />
        <button type="submit" :disabled="loading">Add Member</button>
      </form>
    </section>

    <div class="members-section" v-if="members.length > 0">
      <ul class="member-list">
        <li 
          v-for="member in members"
          :key="String(member.id)"
          class="member-item"
        >
          <span class="username">
            {{ member.display_name || member.username }}
          </span>
          <button
            type="button"
            @click="removeMember(member.id)"
            :aria-label="`Remove ${member.username} from chat`"
            class="remove-btn"
          >
            Remove
          </button>
        </li>
      </ul>

      <p v-if="loading" class="loading-text">Loading members...</p>
    </div>

    <section v-else class="empty-members-section">
      <p>You have no chat selected.</p>
    </section>

    <div v-if="error" role="alert" class="error-message">{{ error }}</div>
    <div v-if="successMessage" role="status" class="success-message">{{ successMessage }}</div>
  </div>
</template>

<style scoped>
.sidebarChatMembers {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

header {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-bottom: 8px;
}

h3 {
  margin: 0;
  font-size: 1.0rem;
}

.add-member-section form {
  display: flex;
  gap: 8px;
}

.add-member-section input {
  flex: 1;
  min-width: 120px;
  max-width: 100%;
}

button {
  padding: 6px 10px;
  border: none;
  border-radius: 8px;
  cursor: pointer;
  background-color: var(--theme-primary);
  color: white;
  font-size: 0.9rem;
}

button:disabled {
  opacity: 0.6;
  cursor: not-allowed;
}

button.remove-btn {
  background-color: #e07a5f;
  margin-left: auto;
}

.member-list {
  list-style: none;
  padding: 0;
  margin: 0;
  display: flex;
  flex-direction: column;
  gap: 6px;
  max-height: 60vh;
  overflow-y: auto;
}

.member-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 8px 10px;
  border-radius: 8px;
  background-color: var(--theme-light-gray);
}

.username {
  margin: 0;
  font-size: 0.95rem;
}

.error-message, .success-message {
  padding: 6px 10px;
  border-radius: 8px;
  font-size: 0.85rem;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.error-message {
  background-color: #e07a5f;
  color: var(--theme-white);
}

.success-message {
  background-color: #61b100;
  color: var(--theme-white);
}

.empty-members-section p {
  margin: 4px 0;
  font-size: 0.9rem;
}

.loading-text {
  margin-top: 8px;
  color: var(--theme-light-gray);
  font-style: italic;
}
</style>
