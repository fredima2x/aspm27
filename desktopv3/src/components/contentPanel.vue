<script setup>
import { nextTick, onMounted, onUnmounted, ref, watch } from "vue";
import Message from "./message.vue";
import get_messages from "../api/requests/get_messages.js";
import { get_cache, set_cache } from "../stores/cache.js";
import send_message from "../api/requests/send_message.js";
import { get_user } from "../api/requests/get_user.js";
import {
  fetchChatPicture,
  removeChatPicture,
  uploadChatPicture,
} from "../api/requests/pictures.js";

const messages = ref([]);
const message_input = ref("");
const message_list = ref("");
const pictureUrl = ref("");
const pictureError = ref("");
const pictureBusy = ref(false);

let pictureRequestId = 0;

const props = defineProps({
  current_user: Object,
  selected_chat_id: String,
  selected_chat: Object,
});

const emit = defineEmits(["back", "picture-updated"]);

let interval;

onMounted(async () => {
  if (props.selected_chat_id) {
    messages.value = get_cache(`messages?chatID=${props.selected_chat_id}`);
    await update_messages();
  }

  interval = setInterval(update_messages, 2000);
});

onUnmounted(() => {
  clearInterval(interval);
  if (pictureUrl.value) URL.revokeObjectURL(pictureUrl.value);
});

watch(
  () => [props.selected_chat?.chatId, props.selected_chat?.chatPictureKey, props.selected_chat?.chatPictureVersion],
  async ([chatId, pictureKey]) => {
    const requestId = ++pictureRequestId;
    if (pictureUrl.value) URL.revokeObjectURL(pictureUrl.value);
    pictureUrl.value = "";
    pictureError.value = "";
    if (!chatId || !pictureKey) return;
    try {
      const blob = await fetchChatPicture(chatId, props.selected_chat?.chatPictureVersion);
      if (requestId === pictureRequestId) pictureUrl.value = URL.createObjectURL(blob);
    } catch {
      pictureError.value = "Could not load this chat picture.";
    }
  },
  { immediate: true },
);

function fallbackColor(identity) {
  let hash = 0;
  for (const character of identity || "chat") {
    hash = (hash * 31 + character.codePointAt(0)) | 0;
  }
  return `hsl(${Math.abs(hash) % 360} 58% 42%)`;
}

async function uploadPicture(event) {
  const file = event.target.files?.[0];
  event.target.value = "";
  if (!file || !props.selected_chat_id) return;
  pictureBusy.value = true;
  pictureError.value = "";
  try {
    const response = await uploadChatPicture(props.selected_chat_id, file);
    if (!response.raw.ok) throw new Error("Upload rejected");
    emit("picture-updated", response.body);
  } catch {
    pictureError.value = "Could not upload the picture. Use a JPEG, PNG, or WebP image smaller than 5 MB.";
  } finally {
    pictureBusy.value = false;
  }
}

async function removePicture() {
  if (!props.selected_chat_id) return;
  pictureBusy.value = true;
  pictureError.value = "";
  try {
    const response = await removeChatPicture(props.selected_chat_id);
    if (!response.raw.ok) throw new Error("Removal failed");
    emit("picture-updated", {
      chat_picture_key: null,
      chat_picture_v: (props.selected_chat?.chatPictureVersion || 0) + 1,
    });
  } catch {
    pictureError.value = "Could not remove the chat picture.";
  } finally {
    pictureBusy.value = false;
  }
}

watch(
  () => props.selected_chat_id,
  async () => {
    await update_messages();
    await scrollToBottom();
  },
);


watch(
  messages,
  async (newMessages) => {
    for (const message of newMessages) {
      await get_message_owner(message.owner_id);
    }
  },
  { immediate: true }
);

async function update_messages() {
  if (!props.selected_chat_id) {
    messages.value = [];
  }

  try {
    const res = await get_messages(props.selected_chat_id, 100, 0);
    if (!res.raw.ok) {
      console.log("Error fetching Messages!", res);
    }
    messages.value = res.body;
  } catch (error) {
    console.log("Error fetching Messages!", error);
    messages.value = get_cache(`messages?chatID=${props.selected_chat_id}`);
  } 
}

async function sendMessage() {
  if (!message_input.value) {
    return;
  }

  const res = await send_message(props.selected_chat_id, message_input.value);

  message_input.value = "";

  if (res.raw.ok) {
    messages.value.push(res.body);
  } else {
    console.error("Failed to send Message!", res);
  }
  await scrollToBottom();
}

async function scrollToBottom() {
  await nextTick();

  if (message_list.value) {
    message_list.value.scrollTop = message_list.value.scrollHeight;
  }
}

async function get_message_owner(id) {
  if (get_cache(`user?id=${id}`)) {
    return get_cache(`user?id=${id}`);
  }

  const res = await get_user(id);

  set_cache(`user?id=${id}`, res.body.username);

  return res.body.username;
}

</script>

<template>
  <div class="content-panel">
    <div v-if="selected_chat" class="profile-panel widget">
      <div class="chat-picture-control">
        <div
          class="chat-picture"
          :style="{ backgroundColor: fallbackColor(selected_chat.chatId) }"
          role="img"
          :aria-label="selected_chat.chatPictureKey ? `${selected_chat.chatName} picture` : `${selected_chat.chatName} picture fallback`"
        >
          <img v-if="pictureUrl" :src="pictureUrl" alt="" />
          <span v-else>{{ Array.from(selected_chat.chatName || 'C')[0]?.toLocaleUpperCase() }}</span>
        </div>
        <div class="picture-actions">
          <label class="picture-action">
            Upload picture
            <input type="file" accept="image/jpeg,image/png,image/webp" :disabled="pictureBusy" @change="uploadPicture" />
          </label>
          <button v-if="selected_chat.chatPictureKey" type="button" class="picture-action" :disabled="pictureBusy" @click="removePicture">Remove picture</button>
        </div>
      </div>
      <div class="chat-picture-title">
        <strong>{{ selected_chat.chatName }}</strong>
        <span v-if="pictureError" role="alert">{{ pictureError }}</span>
      </div>
    </div>
    <div v-else class="profile-panel widget"></div>

    <div class="message-panel widget">
      <template v-if="selected_chat_id">
        <button class="back-to-chats" type="button" @click="emit('back')">
          <span aria-hidden="true">‹</span> Chats
        </button>
        <div class="message-list" ref="message_list">
          <Message
            v-for="(message, index) in messages"
            :key="message.id"
            :message="message.content"
            :message_owner="get_cache(`user?id=${message.owner_id}`) || '...'"
            :own="String(message.owner_id) === String(current_user?.id)"
            :close="index > 0 && String(message.owner_id) === String(messages[index - 1].owner_id)"
          />

          <div class="message-placeholder"></div>
        </div>

        <div class="message-input">
          <input
            v-model="message_input"
            @keydown.enter="sendMessage"
            type="text"
            placeholder="Enter Message..."
          />
          <button @click="sendMessage" class="send-button">
            Send
          </button>
        </div>
      </template>

      <template v-else>
        <div class="chat-placeholder">
          <h1 class="chat-placeholder-text">
            You have no Chat selected!
          </h1>
          <img src="" alt="logo" class="chat-placeholder-img" />
        </div>
      </template>
    </div>
  </div>
</template>

<style scoped>
@import "../assets/styles/general.css";
@import "../assets/styles/root.css";

.content-panel {
  display: flex;
  grid-column: 2;
  flex-direction: column;
  min-width: 0;
  min-height: 0;
  width: 100%;
  height: 100%;
  margin: 0;
}

.message-panel {
  flex: 1 1 auto;
  min-width: 0;
  min-height: 0;
}

.message-list {
  flex: 1;
  min-width: 0;
  min-height: 0;

  overflow-y: auto;
  overflow-x: hidden;

  background-color: var(--theme-gray);
  border-radius: 10px;
}

.message-list {
  /* Scrollbar verstecken */
  scrollbar-width: none; /* Firefox */
  -ms-overflow-style: none; /* Internet Explorer */
}

.message-list::-webkit-scrollbar {
  display: none; /* Chrome, Edge, Safari */
}

.widget {
  display: flex;
  flex-direction: column;
  margin: 10px;
  padding: 10px;
  background-color: var(--theme-gray);
  border-radius: 10px;
}

.back-to-chats {
  display: none;
}

.message-input {
  display: flex;
  flex-shrink: 0;
  gap: 10px;
  padding: 10px 0 max(0px, env(safe-area-inset-bottom, 0px));
  border-top: 3px solid var(--theme-primary);
}

.message-input input {
  flex: 1;
  margin: 0;
  border: 1px solid var(--theme-light-gray);
}

.send-button {
  width: 80px;
  margin: 0;
}

.message-placeholder {
  width: 100%;
  height: 10px;
}

.chat-placeholder {
  width: 100%;
  height: 100%;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
}

@media (max-width: 600px) {
  .content-panel {
    grid-column: 1;
  }

  .message-input {
    padding-bottom: 0;
  }

  .back-to-chats {
    display: inline-flex;
    align-items: center;
    align-self: flex-start;
    gap: 6px;
    min-height: 44px;
    padding: 8px 12px;
    margin: 0 0 8px;
  }

  .back-to-chats span {
    font-size: 1.5rem;
    line-height: 1;
  }
}

.profile-panel {
  flex: 0 0 100px;
  min-width: 0;
  width: auto;
  margin-bottom: 0;
  flex-direction: row;
  align-items: center;
  gap: 16px;
}

.chat-picture-control {
  position: relative;
  flex: 0 0 auto;
}

.chat-picture {
  display: grid;
  width: 72px;
  height: 72px;
  place-items: center;
  overflow: hidden;
  border-radius: 50%;
  color: white;
  font-size: 2rem;
  font-weight: 700;
}

.chat-picture img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.picture-actions {
  position: absolute;
  z-index: 2;
  top: 50%;
  left: calc(100% - 2px);
  display: flex;
  gap: 6px;
  padding: 8px;
  border-radius: 8px;
  background: var(--theme-gray);
  box-shadow: 0 4px 16px rgb(0 0 0 / 35%);
  opacity: 0;
  pointer-events: none;
  transform: translateY(-50%);
  transition: opacity 120ms ease;
}

.chat-picture-control:hover .picture-actions,
.chat-picture-control:focus-within .picture-actions {
  opacity: 1;
  pointer-events: auto;
}

.picture-action {
  display: inline-flex;
  align-items: center;
  padding: 6px 9px;
  border: 1px solid var(--theme-primary);
  border-radius: 6px;
  color: var(--theme-white);
  white-space: nowrap;
  cursor: pointer;
}

.picture-action input {
  position: absolute;
  width: 1px;
  height: 1px;
  overflow: hidden;
  clip: rect(0, 0, 0, 0);
}

.chat-picture-title {
  display: flex;
  flex-direction: column;
  min-width: 0;
  color: var(--theme-white);
}

.chat-picture-title span {
  color: #ffb4b4;
  font-size: 0.8rem;
}

@media (prefers-reduced-motion: reduce) {
  .picture-actions {
    transition: none;
  }
}
</style>
