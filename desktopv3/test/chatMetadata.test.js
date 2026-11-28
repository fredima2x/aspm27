import test from "node:test";
import assert from "node:assert/strict";
import { getChatMetadata } from "../src/util/chatMetadata.js";

test("returns the name and description for the selected chat", () => {
  const chats = [
    { chatId: "one", chatName: "First", chatDesc: "First chat" },
    { chatId: "two", chatName: "Second", chatDesc: "Second chat" },
  ];

  assert.deepEqual(getChatMetadata(chats, "two"), {
    chatName: "Second",
    chatDesc: "Second chat",
  });
});

test("returns null when no chat is selected or the selected chat is unknown", () => {
  const chats = [{ chatId: "one", chatName: "First", chatDesc: "First chat" }];

  assert.equal(getChatMetadata(chats, ""), null);
  assert.equal(getChatMetadata(chats, "missing"), null);
});
