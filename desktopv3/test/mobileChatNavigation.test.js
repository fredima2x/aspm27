import test from "node:test";
import assert from "node:assert/strict";
import { createMobileChatNavigation } from "../src/util/mobileChatNavigation.js";

test("selecting a chat shows the conversation and back returns to the chat list", () => {
  const navigation = createMobileChatNavigation();

  assert.equal(navigation.isChatOpen.value, false);
  navigation.openChat();
  assert.equal(navigation.isChatOpen.value, true);
  navigation.showChats();
  assert.equal(navigation.isChatOpen.value, false);
});
