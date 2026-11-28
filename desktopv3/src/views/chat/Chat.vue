<script setup>
import sidebar from "../../components/sidebar.vue";
import contentPanel from "../../components/contentPanel.vue";
import { onMounted, onUnmounted, ref } from "vue";
import get_profile from "../../api/requests/get_profile.js";
import { get_cache, set_cache } from "../../stores/cache.js";
import { createMobileChatNavigation } from "../../util/mobileChatNavigation.js";

const selected_chat_id = ref("")
const selected_chat = ref(null)
const current_user = ref("")
const emit = defineEmits(["chat_metadata"]);
const { isChatOpen, openChat, showChats } = createMobileChatNavigation();

function handle_select_chat(chatId) {
  selected_chat_id.value = chatId || "";
  const cachedChats = get_cache("chats") || [];
  selected_chat.value = cachedChats.find((chat) => chat.chatId === selected_chat_id.value) || null;
  set_cache("lastSelectedChat", selected_chat_id.value);
  if (selected_chat_id.value) {
    openChat();
  } else {
    showChats();
  }
}

function handle_selected_chat(chat) {
  selected_chat.value = chat;
}

function handle_chat_metadata(metadata) {
  emit("chat_metadata", metadata);
}

function handle_chat_picture_updated(picture) {
  if (!selected_chat.value) return;
  selected_chat.value = {
    ...selected_chat.value,
    chatPictureKey: picture.chat_picture_key,
    chatPictureVersion: picture.chat_picture_v,
  };
  const chats = get_cache("chats") || [];
  set_cache("chats", chats.map((chat) => chat.chatId === selected_chat.value.chatId ? selected_chat.value : chat));
}

async function get_current_user() {
  const res = await get_profile()
  if (!res.raw.ok) { return };
  current_user.value = res.body.user;
}

onMounted(async () => {
  selected_chat_id.value = get_cache("lastSelectedChat") || "";
  const cachedChats = get_cache("chats") || [];
  selected_chat.value = cachedChats.find((chat) => chat.chatId === selected_chat_id.value) || null;
  if (selected_chat_id.value) {
    openChat();
  }
  await get_current_user();
})

onUnmounted(() => {
  emit("chat_metadata", null);
});

</script>

<template>
  <div class="app-background" :class="{ 'mobile-chat-open': isChatOpen }">
    <sidebar
      @select_chat="handle_select_chat"
      @selected_chat="handle_selected_chat"
      @chat_metadata="handle_chat_metadata"
    />
    <contentPanel
      :current_user="current_user"
      :selected_chat_id="selected_chat_id"
      :selected_chat="selected_chat"
      @picture-updated="handle_chat_picture_updated"
      @back="showChats"
    />
  </div>
</template>

<style scoped>
* {
  box-sizing: border-box;
}

.app-background {
  display: grid;
  grid-template-columns: clamp(200px, 35vw, 350px) minmax(0, 1fr);
  grid-template-rows: minmax(0, 1fr);
  width: 100vw;
  height: 100%;
  min-height: 0;
  margin: 0;
  padding: 0;
  overflow: hidden;
}

@media (max-width: 600px) {
  .app-background {
    grid-template-columns: minmax(0, 1fr);
  }

  .app-background:not(.mobile-chat-open) :deep(.content-panel) {
    display: none;
  }

  .app-background.mobile-chat-open :deep(.sidebar) {
    display: none;
  }
}
</style>
