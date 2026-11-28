import { apiFetch } from "../client.js";

export function get_chat_members(chatId) {
  return apiFetch(`/chats/${chatId}/users`, { method: "GET" });
}

export function add_chat_member(chatId, userId) {
  return apiFetch(`/chats/${chatId}/users/${userId}`, { method: "POST" });
}



export function remove_chat_member(chatId, userId) {
  return apiFetch(`/chats/${chatId}/users/${userId}`, { method: "DELETE" });
}
