<script setup>
import { ref } from 'vue';

const emit = defineEmits(['close', 'create']);
const chatName = ref('');
const chatDesc = ref('');
const warning = ref('');

function closeDialog() {
  warning.value = '';
  emit('close');
}

function submitCreateChat() {
  const trimmedName = chatName.value.trim();
  const trimmedDesc = chatDesc.value.trim();

  if (!trimmedName) {
    warning.value = 'Chat name cannot be empty.';
    return;
  }

  if (trimmedName.length < 3) {
    warning.value = 'Chat name must be at least 3 characters.';
    return;
  }

  warning.value = '';
  emit('create', {
    chatName: trimmedName,
    chatDesc: trimmedDesc,
  });
}

function handle_input() {
  warning.value = '';
}
</script>

<template>
  <div class="backdrop">
    <div class="chatCreationDialog">
      <form @submit.prevent="submitCreateChat">
        <p>Enter chat name:</p>
        <input @input="handle_input" v-model="chatName" maxlength="24" type="text" placeholder="e.g. 'Class-chat' or 'Goon-Corner'" />
        <p>Enter chat description:</p>
        <textarea @input="handle_input" v-model="chatDesc" maxlength="250" placeholder="A short Description of your Chat! (optional)" />
        <p v-show="warning" class="warn-text">{{ warning }}</p>
        <button type="submit">Create chat</button>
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

  .chatCreationDialog {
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

</style>
