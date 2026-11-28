import { ref } from "vue";

export function createMobileChatNavigation() {
  const isChatOpen = ref(false);

  return {
    isChatOpen,
    openChat() {
      isChatOpen.value = true;
    },
    showChats() {
      isChatOpen.value = false;
    },
  };
}
