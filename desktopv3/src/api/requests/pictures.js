import { apiBlobFetch, apiFetch } from "../client.js";
import { preparePicture } from "../../util/pictureUpload.js";

async function upload(endpoint, file) {
  const form = new FormData();
  form.append("file", await preparePicture(file));
  return apiFetch(endpoint, { method: "POST", body: form });
}

export function uploadProfilePicture(file) {
  return upload("/profile/picture", file);
}

export function removeProfilePicture() {
  return apiFetch("/profile/picture", { method: "DELETE" });
}

export function fetchProfilePicture(userId, version = 0) {
  return fetchUserPicture(userId, version);
}

export function fetchUserPicture(userId, version = 0) {
  return apiBlobFetch(`/users/id/${userId}/picture?v=${encodeURIComponent(version)}`);
}

export function uploadChatPicture(chatId, file) {
  return upload(`/chats/${chatId}/picture`, file);
}

export function removeChatPicture(chatId) {
  return apiFetch(`/chats/${chatId}/picture`, { method: "DELETE" });
}

export function fetchChatPicture(chatId, version = 0) {
  return apiBlobFetch(`/chats/${chatId}/picture?v=${encodeURIComponent(version)}`);
}
