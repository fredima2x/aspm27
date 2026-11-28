import {
  add_chat_member,
} from "../api/requests/chat_members.js";
import { get_user } from "../api/requests/get_user.js";

export async function addChatMemberByUsername(chatId, username, members) {
  const normalizedUsername = username.trim();
  if (!normalizedUsername) return { status: "username-required" };

  const lookup = await get_user(normalizedUsername);
  if (!lookup.raw.ok || !lookup.body?.id) return { status: "user-not-found" };

  const member = lookup.body;
  if (members.some((current) => String(current.id) === String(member.id))) {
    return { status: "already-member" };
  }

  const response = await add_chat_member(chatId, member.id);
  return response.raw.ok
    ? { status: "added", member }
    : { status: "add-failed" };
}
