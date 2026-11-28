<script setup>
import { onMounted } from "vue";
import fullscreenIcon from "../assets/fullscreen-icon.svg";
import quitIcon from "../assets/quit-icon.svg";

defineProps({
  chatName: { type: String, default: "" },
  chatDesc: { type: String, default: "" },
});

let isTauri = Boolean(window.__TAURI_INTERNALS__);
let currentWindow;

async function attachCurrentWindow() {
  if (!isTauri) {
    return;
  }

  try {
    const { getCurrentWindow } = await import("@tauri-apps/api/window");
    currentWindow = getCurrentWindow();
  } catch {
    currentWindow = null;
    console.error("Issue Loading Current Window!, Removing Header...");
    isTauri = false;
  }
}

onMounted(async () => {
  await attachCurrentWindow();
});

function toggleFullscreen() {
  if (!isTauri) {
    return;
  }
  currentWindow.setFullscreen(!currentWindow.isFullscreen());
}

function quit() {
  if (!isTauri) {
    return;
  }
  currentWindow.close();
}

function startDragging() {
  if (!isTauri || !currentWindow) {
    return;
  }
  currentWindow.startDragging();
}
</script>

<template>
  <template v-if="isTauri">
    <header @mousedown="startDragging">
      <div class="app-controls">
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
      <div v-if="chatName || chatDesc" class="chat-details">
        <strong class="chat-name">{{ chatName }}</strong>
        <span v-if="chatDesc" class="chat-description">{{ chatDesc }}</span>
      </div>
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
  flex: 0 0 auto;
  align-items: center;
  justify-content: flex-start;
  min-height: 20px;
}

.chat-details {
  display: flex;
  align-items: baseline;
  gap: 8px;
  min-width: 0;
  overflow: hidden;
  white-space: nowrap;
  cursor: default;
}

.chat-name,
.chat-description {
  overflow: hidden;
  text-overflow: ellipsis;
}

.chat-name {
  flex: 0 1 auto;
}

.chat-description {
  flex: 1 1 auto;
  opacity: 0.75;
}

header .icon {
  width: 16px;
  filter: brightness(0) invert(1);
}

header button {
  background: none;
  border: none;
  cursor: pointer;
  padding: 4px;
  margin: 0;
}
</style>
