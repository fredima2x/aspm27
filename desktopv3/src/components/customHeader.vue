<script setup>
import { onMounted, ref } from "vue";
import fullscreenIcon from "../assets/fullscreen-icon.svg";
import quitIcon from "../assets/quit-icon.svg";

defineProps({
  chatName: { type: String, default: "" },
  chatDesc: { type: String, default: "" },
  selectedChatId: { type: String, default: "" },
});

let isTauri = Boolean(window.__TAURI_INTERNALS__);
let currentWindow;

async function attachCurrentWindow() {
  if (!isTauri) return;
  try {
    const { getCurrentWindow } = await import("@tauri-apps/api/window");
    currentWindow = getCurrentWindow();
  } catch {
    console.error("Issue loading current window, removing header controls...");
    isTauri = false;
  }
}

onMounted(async () => { await attachCurrentWindow(); });

function toggleFullscreen() {
  if (!isTauri) return;
  currentWindow.setFullscreen(!currentWindow.isFullscreen());
}

function quit() {
  if (!isTauri) return;
  currentWindow.close();
}

function startDragging() {
  if (!isTauri || !currentWindow) return;
  currentWindow.startDragging();
}

const showMembersPanel = ref(false);
import SidebarChatMembers from './sidebarChatMembers.vue';

const emit = defineEmits(["chat_metadata"]);
defineSlots();
</script>

<template>
  <template v-if="isTauri">
    <header @mousedown="startDragging">
      <div class="app-controls" style="position: absolute; left: 12px;">
        <!-- Member management button -->
        <button
          type="button"
          aria-label="User management"
          :class="{ 'active': showMembersPanel }"
          @click="showMembersPanel = !showMembersPanel"
          @mousedown.stop
          class="app-control-members"
        >
          <svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true">
            <path fill="currentColor" d="M7 12c2.21 0 4-1.79 4-4s-1.79-4-4-4S3 5.79 3 8s1.79 4 4 4zM3.29 12c-.55 0-1 .45-1 1s.45 1 1 1 1-.45 1-1-.45-1-1-1zm3.71 0c.55 0 1-.45 1-1s-.45-1-1-1-1 .45-1 1 .45 1 1 1zM17 12c2.21 0 4-1.79 4-4s-1.79-4-4-4-4 1.79-4 4 1.79 4 4 4zM13.29 12c-.55 0-1 .45-1 1s.45 1 1 1 1-.45 1-1-.45-1-1-1zm3.71 0c.55 0 1-.45 1-1s-.45-1-1-1-1 .45-1 1 .45 1 1 1zM12 6c-3.31 0-6 2.69-6 6s2.69 6 6 6 6-2.69 6-6-2.69-6-6-6z"/>
          </svg>
        </button>

        <!-- Fullscreen and Quit buttons -->
        <button
          @click="toggleFullscreen"
          @mousedown.stop
          class="app-control-fullscreen"
        >
          <img :src="fullscreenIcon" class="icon" alt="Fullscreen" />
        </button>
        <button
          @click="quit"
          @mousedown.stop
          class="app-control-quit"
        >
          <img :src="quitIcon" class="icon" alt="Quit" />
        </button>
      </div>

      <!-- Chat details and router-view -->
      <slot name="content">
        <template v-if="selectedChatId || chatName">
          <strong class="chat-name">{{ chatName }}</strong>
          <span v-if="chatDesc" class="chat-description">{{ chatDesc }}</span>
        </template>
        <div v-else class="chat-placeholder-text">Select a chat</div>
      </slot>

      <!-- Member panel (shown in place of content when toggled) -->
      <slot name="members-panel">
        <SidebarChatMembers :chat-id="selectedChatId || ''" />
      </slot>
    </header>
  </template>
</template>

<style scoped>
header {
  display: flex;
  align-items: center;
  gap: 12px;
  box-sizing: border-box;
  background-color: var(--theme-gray);
  position: sticky;
  padding: 5px;
  margin: 0;
  right: 0;
  left: 0;
  top: 0;
  height: 30px;
  border-bottom: solid 3px var(--theme-primary);
  cursor: grab;
  z-index: 10;
}

.app-controls {
  display: flex;
  align-items: center;
  gap: 8px;
}

.chat-name {
  overflow: hidden;
  text-overflow: ellipsis;
  flex: 0 1 auto;
}

.chat-description {
  flex: 1 1 auto;
  opacity: 0.75;
}

.chat-placeholder-text {
  color: var(--theme-white);
  opacity: 0.75;
}

.app-control-members,
.app-control-fullscreen,
.app-control-quit {
  background: none;
  border: none;
  cursor: pointer;
  padding: 4px;
  margin: 0;
  display: flex;
  align-items: center;
}

.app-control-members.active .icon,
.app-control-fullscreen:hover .icon,
.app-control-quit:hover .icon {
  filter: brightness(0) invert(1);
}

.icon {
  width: 18px;
  height: 18px;
  filter: grayscale(1);
}

header button:focus-visible {
  outline: 2px solid var(--theme-white);
  border-radius: 6px;
  position: relative;
}
</style>
