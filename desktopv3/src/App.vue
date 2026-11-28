<script setup>
import { onMounted, onUnmounted, ref } from "vue";
import customHeader from './components/customHeader.vue';

const currentChatMetadata = ref(null);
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
});

onUnmounted(() => {
    visualViewport?.removeEventListener("resize", updateAppHeight);
    window.removeEventListener("resize", updateAppHeight);
    document.documentElement.style.removeProperty("--app-viewport-height");
});
</script>

<template>
    <customHeader
      :chat-name="currentChatMetadata?.chatName || ''"
      :chat-desc="currentChatMetadata?.chatDesc || ''"
    />
    <router-view @chat_metadata="currentChatMetadata = $event" />
</template>

<style>
@import '/src/assets/styles/root.css';

html,
body,
#app {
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
