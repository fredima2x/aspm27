import { BASE_SERVER_URL } from "../config/config.js"
import { clear_token, get_token } from "../stores/token.js"

function createRequestHeaders(options = {}) {
  const token = get_token();
  const isFormData = typeof FormData !== "undefined" && options.body instanceof FormData;
  return {
    ...(!isFormData ? { "Content-Type": "application/json" } : {}),
    ...(token ? { Authorization: `Bearer ${token}` } : {}),
    ...(options.headers || {}),
  };
}

function handleUnauthorized(response, endpoint) {
  if (response.status === 401 && endpoint !== "/login") {
    clear_token();
    window.location.hash = "#/login";
  }
}

export async function apiFetch(endpoint, options = {}) {
  const requestHeaders = createRequestHeaders(options);

  try {
    const response = await fetch(`${BASE_SERVER_URL}${endpoint}`, {
      ...options,
      headers: requestHeaders
    });

    handleUnauthorized(response, endpoint);

    const contentType = response.headers.get("content-type") || "";
    if (contentType.includes("application/json")) {
      return {
        raw: response,
        body: await response.json(),
      };
    } else {
      return {
        raw: response,
        body: {
          "non_json": true
        },
      }
    }

  } catch (error) {
    console.error("Network error:", error);
    throw error;
  }
}

export async function apiBlobFetch(endpoint) {
  try {
    const response = await fetch(`${BASE_SERVER_URL}${endpoint}`, {
      method: "GET",
      headers: createRequestHeaders(),
    });
    handleUnauthorized(response, endpoint);
    if (!response.ok) {
      throw new Error(`Picture request failed with status ${response.status}`);
    }
    return response.blob();
  } catch (error) {
    console.error("Network error:", error);
    throw error;
  }
}

// Testing
export function generateUuid() {
  if (globalThis.crypto && typeof globalThis.crypto.randomUUID === "function") {
    return globalThis.crypto.randomUUID();
  }

  return "xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx".replace(/[xy]/g, (char) => {
    const value = Math.floor(Math.random() * 16);
    const replacement = char === "x" ? value : (value & 0x3) | 0x8;
    return replacement.toString(16);
  });
}