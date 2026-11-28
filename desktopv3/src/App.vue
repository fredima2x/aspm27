<script setup>
import customHeader from './components/customHeader.vue';
import { get_cache } from './stores/cache.js';

const currentChatMetadata = ref(null);
const selectedChatId = ref(get_cache("lastSelectedChat") || "");

let visualViewport;

function updateAppHeight() {
  if (visualViewport) {
    document.documentElement.style.setProperty("--app-viewport-height", `${visualViewport.height}px`);
  }
}

onMounted(() => {
  visualViewport = window.visualViewport;
  updateAppHeight();
  visualViewport?.addEventListener("resize", updateAppHeight);
  window.addEventListener("resize", updateAppHeight);

  // Set selected chat on load
  const chats = get_cache("chats") || [];
  if (chats.length > 0) {
    selectedChatId.value = get_cache("lastSelectedChat") || chats[0].chatId;
  }
});

onUnmounted(() => {
  visualViewport?.removeEventListener("resize", updateAppHeight);
  window.removeEventListener("resize", updateAppHeight);
  document.documentElement.style.removeProperty("--app-viewport-height");
});
</script>

<template>
  <customHeader
    :selected-chat-id="selectedChatId"
    @chat_metadata="currentChatMetadata = $event"
    name="content"
  />
</template>

<style>
@import '/src/assets/styles/root.css';

html, body, #app {
  margin: 0;
  padding: 0;
  width: 100%;
  height: 100%;
  background-color: black;
  display: flex;
  gap: 10px;
  box-sizing: border-box;
}

#app {
  height: 100vh;
  height: var(--app-viewport-height, 100dvh);
  min-height: 0;
  padding: env(safe-area-inset-top, 0px) env(safe-area-inset-right, 0px)
    env(safe-area-inset-bottom, 0px) env(safe-area-inset-left, 0px);
  display: flex;
  flex-direction: column;
}
</style>
