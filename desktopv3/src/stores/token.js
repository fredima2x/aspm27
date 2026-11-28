import { TOKEN_STORAGE_KEY } from "./locations.js";

export function save_token(token) {
  try {
    localStorage.setItem(TOKEN_STORAGE_KEY, token);
    return true
  } catch {
    return false
  }
}

export function clear_token() {
  try {
    localStorage.removeItem(TOKEN_STORAGE_KEY);
    return true;
  } catch {
    return false;
  }
}

export function get_token() {
  try {
    const auth_token = localStorage.getItem(TOKEN_STORAGE_KEY);
    return auth_token;
  } catch {
    return false;
  }
}
