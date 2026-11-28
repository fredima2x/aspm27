<script setup>
import sidebar from "../../components/sidebar.vue";
import contentPanel from "../../components/contentPanel.vue";
import { onMounted, ref } from "vue";
import get_profile from "../../api/requests/get_profile.js";
import { get_cache, set_cache } from "../../stores/cache.js";

const selected_chat_id = ref("")
const selected_chat = ref(null)
const current_user = ref("")

function handle_select_chat(chat) {
  selected_chat.value = chat;
  selected_chat_id.value = chat?.chatId || "";
  set_cache("lastSelectedChat", selected_chat_id.value);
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
  selected_chat_id.value = get_cache('lastSelectedChat') ? get_cache('lastSelectedChat') : '';
  const cachedChats = get_cache("chats") || [];
  selected_chat.value = cachedChats.find((chat) => chat.chatId === selected_chat_id.value) || null;
  await get_current_user();
})

</script>

<template>
  <div class="app-background">
    <sidebar @select_chat="handle_select_chat"/>
    <contentPanel
      :current_user="current_user"
      :selected_chat_id="selected_chat_id"
      :selected_chat="selected_chat"
      @picture-updated="handle_chat_picture_updated"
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
  height: 100vh;
  margin: 0;
  padding: 0;
  overflow: hidden;
}

@media (max-width: 500px) {
  .app-background {
    grid-template-columns: minmax(0, 1fr);
  }
}
</style>
