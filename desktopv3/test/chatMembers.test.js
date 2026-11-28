import assert from "node:assert/strict";
import test from "node:test";
import {
  add_chat_member,
  get_chat_members,
  remove_chat_member,
} from "../src/api/requests/chat_members.js";
import { addChatMemberByUsername } from "../src/util/chatMembers.js";

async function withFetchResponse(callback) {
  const previousFetch = globalThis.fetch;
  const requests = [];
  globalThis.fetch = async (url, options) => {
    requests.push({ url: new URL(url), options });
    return new Response(null, { status: 200 });
  };

  try {
    await callback(requests);
  } finally {
    globalThis.fetch = previousFetch;
  }
}

test("chat member requests use the existing list, add, and remove API routes", async () => {
  await withFetchResponse(async (requests) => {
    await get_chat_members("chat-123");
    await add_chat_member("chat-123", "user-456");
    await remove_chat_member("chat-123", "user-456");

    assert.deepEqual(
      requests.map(({ url, options }) => [url.pathname, options.method]),
      [
        ["/chats/chat-123/users", "GET"],
        ["/chats/chat-123/users/user-456", "POST"],
        ["/chats/chat-123/users/user-456", "DELETE"],
      ],
    );
  });
});

test("adding by username looks up the user before posting their user ID", async () => {
  const previousFetch = globalThis.fetch;
  const requests = [];
  globalThis.fetch = async (url, options) => {
    const parsedUrl = new URL(url);
    requests.push({ url: parsedUrl, options });
    if (parsedUrl.pathname === "/users/name/alex") {
      return new Response(
        JSON.stringify({
          id: "user-456",
          username: "alex",
          display_name: "Alex",
          avatar_key: null,
          avatar_v: 0,
        }),
        { status: 200, headers: { "content-type": "application/json" } },
      );
    }
    return new Response(null, { status: 200 });
  };

  try {
    const result = await addChatMemberByUsername("chat-123", " alex ", []);
    assert.equal(result.status, "added");
    assert.deepEqual(
      requests.map(({ url, options }) => [url.pathname, options.method]),
      [
        ["/users/name/alex", "GET"],
        ["/chats/chat-123/users/user-456", "POST"],
      ],
    );
  } finally {
    globalThis.fetch = previousFetch;
  }
});
