<script setup>
import { ref } from "vue";

const props = defineProps({
  chatName: {
    type: String,
    default: "",
  },
  chatDesc: {
    type: String,
    default: "",
  },
  createdAt: {
    type: String,
    default: "",
  },
});

const emit = defineEmits(["close", "edit", "delete"]);
const chatName = ref("");
const chatDesc = ref("");
const warning = ref("");
const createdAt = ref("");

chatName.value = props.chatName;
chatDesc.value = props.chatDesc;
createdAt.value = props.createdAt;

function closeDialog() {
  warning.value = "";
  emit("close");
}

function submitEditChat() {
  const trimmedName = chatName.value.trim();
  const trimmedDesc = chatDesc.value.trim();

  if (!trimmedName) {
    warning.value = "Chat name cannot be empty.";
    return;
  }

  if (trimmedName.length < 3) {
    warning.value = "Chat name must be at least 3 characters.";
    return;
  }

  warning.value = "";
  emit("edit", {
    chatName: trimmedName,
    chatDesc: trimmedDesc,
  });
}

function handle_input() {
  warning.value = "";
}

function deleteChat() {
  emit("delete");
}
</script>

<template>
  <div class="backdrop" @click.stop>
    <div class="chatSettingsDialog" @contextmenu.stop.prevent>
      <form @submit.prevent="submitEditChat">
        <p>Enter new Chat name:</p>
        <input
          @input="handle_input"
          v-model="chatName"
          maxlength="24"
          type="text"
          placeholder="e.g. 'Goon-Corner'"
        />
        <p>Enter new Chat description:</p>
        <textarea
          @input="handle_input"
          v-model="chatDesc"
          maxlength="25"
          placeholder="A short Description of your Chat! (optional)"
        />
        <p v-show="warning" class="warn-text">{{ warning }}</p>
        <div class="buttons">
          <button type="submit">Save changes</button>
          <button type="button" class="delete-button" @click="deleteChat">Delete Chat</button>
        </div>
        <p class="created-at">Created: {{ createdAt }}</p>
        <p @click="closeDialog" class="close-button">x</p>
      </form>
    </div>
  </div>
</template>

<style scoped>
@import "../assets/styles/general.css";
@import "../assets/styles/root.css";

textarea {
  height: 100px;
  width: min(300px, 100%);
  resize: none;
}

.backdrop {
  backdrop-filter: blur(7px);
  position: fixed;
  inset: 0;
  min-height: 100vh;
  min-height: 100dvh;
  box-sizing: border-box;
  display: grid;
  place-items: center;
  overflow-y: auto;
  padding: max(16px, env(safe-area-inset-top, 0px)) max(16px, env(safe-area-inset-right, 0px))
    max(16px, env(safe-area-inset-bottom, 0px)) max(16px, env(safe-area-inset-left, 0px));
  z-index: 10;
}

.chatSettingsDialog {
  background-color: var(--theme-light-gray);
  border-radius: var(--theme-round-edges);
  padding: 10px;
  box-shadow: 0 0 5px var(--theme-light-gray);
  position: relative;
  width: min(100%, 340px);
  box-sizing: border-box;
}

.close-button {
  position: absolute;
  top: -5px;
  right: 10px;
  cursor: pointer;
  font-size: 1em;
  font-weight: bold;
}

.warn-text {
  color: var(--theme-red);
}

.buttons {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.delete-button {
  background-color: var(--theme-red);
}
</style>
