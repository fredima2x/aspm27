export function getChatMetadata(chats, selectedChatId) {
  if (!selectedChatId || !Array.isArray(chats)) {
    return null;
  }

  const chat = chats.find(
    (candidate) => String(candidate.chatId) === String(selectedChatId),
  );

  return chat
    ? { chatName: chat.chatName, chatDesc: chat.chatDesc }
    : null;
}
