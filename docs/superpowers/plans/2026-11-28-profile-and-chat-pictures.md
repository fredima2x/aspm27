# Profile and Chat Pictures Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Let users manage profile pictures in `/settings` and let chat members manage chat pictures by hovering over the picture in the selected chat's top bar.

**Architecture:** The Axum backend stores validated image files in a server-owned directory and stores opaque keys and monotonically increasing versions in SQLite. Authenticated APIs handle upload, retrieval, and removal; profile mutations are scoped to the caller and chat mutations/retrieval require membership. The Vue client uses those APIs in settings and the chat top bar, with deterministic initial/color fallbacks.

**Tech Stack:** Rust 2024, Axum multipart, SQLx SQLite, existing `image` crate, Vue 3, Fetch.

**Spec:** `docs/superpowers/specs/2026-11-28-profile-and-chat-pictures-design.md`

## Global Constraints

- Keep existing Axum, SQLite, and image dependencies; do not add storage services or frontend dependencies.
- Bound file size and accepted formats; reject invalid image data rather than trusting the upload MIME type.
- Preserve old image files safely during replacement until the metadata update succeeds; clean up obsolete files after success where feasible.
- Existing database initialization uses `CREATE TABLE IF NOT EXISTS`; adding a chat column needs an upgrade path for already-created databases.
- Profile mutations operate only on the authenticated user's profile; chat-picture mutation and retrieval require membership.
- Put profile-picture controls in `/settings`; put chat-picture controls on hover over the selected chat's top-bar picture.

## Review Focus

- Non-image or corrupt upload data is rejected without replacing the current picture; test in Task 1.
- Oversized uploads are rejected before image decoding and do not write a file; test in Task 1.
- A non-member cannot read, upload, or remove a chat picture; test in Task 1.
- A profile upload/removal cannot affect another user's picture; test in Task 1.
- Existing databases without chat picture columns continue to start and retain existing data; test in Task 1.

---

### Task 1: Backend picture storage, schema, and authenticated API

**Files:**
- Modify: `server/src/libs/db/setup.rs` — add safe idempotent SQLite migration for chat picture key/version.
- Modify: `server/src/libs/models/db_objects.rs` — expose nullable picture keys and versions in API-safe user/chat records; do not serialize password hashes.
- Modify: `server/src/libs/db/user.rs` — read/update user picture metadata.
- Modify: `server/src/libs/db/chats.rs` — read/update chat picture metadata.
- Modify: `server/src/libs/handler/avatars.rs` — implement profile/chat upload, removal, and retrieval handlers plus filesystem helpers (or split storage helpers into a focused module if this file becomes unwieldy).
- Modify: `server/src/libs/handler.rs` — expose picture routes' handler module if needed.
- Modify: `server/src/main.rs` — register profile and chat picture routes.
- Test: inline Rust tests in the picture storage/handler module or a focused `server/tests/pictures.rs` integration test.

**Interfaces:**
- Upload endpoints accept one multipart image field; return the current image metadata as JSON on success.
- Removal endpoints are authenticated `DELETE` operations and return `204 No Content`.
- Image GET endpoints return decoded image bytes with the detected/normalized content type; profile reads require authentication, and chat reads additionally require membership.
- Use per-resource opaque file keys plus integer versions; versions increment on each mutation including removal, to invalidate client caches.

- [ ] **Step 1: Add failing database/storage/API tests**

Test names and expected behavior:
- `picture_metadata_migration_adds_chat_columns_to_existing_schema` — create a legacy `chats` table, run setup, and assert picture key/version columns exist while existing chat data remains.
- `profile_picture_upload_rejects_non_image_and_oversized_files` — assert `400 Bad Request` and no metadata/file mutation.
- `profile_picture_upload_and_remove_increment_version` — upload a valid image, then delete it; assert metadata key transitions and version increments both times.
- `chat_picture_routes_require_membership` — assert a non-member receives `403 Forbidden` for GET, upload, and DELETE.
- `profile_picture_changes_are_scoped_to_authenticated_user` — assert upload/remove change only the caller's row.

- [ ] **Step 2: Run the new focused tests and confirm they fail**

Run: `cd server && cargo test pictures`
Expected: FAIL because migration, routes, and picture persistence are not implemented.

- [ ] **Step 3: Implement schema migration, metadata access, and file storage**

Add an idempotent chat column upgrade using SQLite schema inspection before `ALTER TABLE`, since `CREATE TABLE IF NOT EXISTS` alone does not migrate existing databases. Store files under a dedicated `server/data/pictures` directory; generate opaque UUID keys, enforce a 5 MiB upload cap, accept JPEG/PNG/WebP decoded by the existing image crate, and persist normalized image bytes. Never use the submitted filename or MIME type as authority. Write a replacement before updating metadata; remove the previous file only after a successful metadata update. On removal, clear the key and increment the version.

- [ ] **Step 4: Implement and register authenticated profile/chat picture routes**

Add routes for current-user profile picture upload, delete, and GET, and chat picture upload, delete, and GET keyed by chat UUID. Validate caller membership for all chat picture actions, map invalid upload errors to `400`, oversized upload to `413`, missing pictures to `404`, and access failures to `403`.

- [ ] **Step 5: Run focused Rust tests and compile checks**

Run: `cd server && cargo test pictures`
Expected: PASS all picture tests.
Run: `cd server && cargo check`
Expected: PASS.

---

### Task 2: Frontend API helpers and metadata wiring

**Files:**
- Modify: `desktopv3/src/api/client.js` — allow multipart requests without forcing JSON content type; add authenticated binary response handling as needed.
- Create: `desktopv3/src/api/requests/pictures.js` — profile/chat upload, delete, and authenticated image-fetch helpers.
- Modify: `desktopv3/src/views/chat/Chat.vue` — keep selected chat metadata available to the top-bar component.
- Modify: `desktopv3/src/components/sidebar.vue` — preserve picture key/version fields when mapping chat responses.
- Test: `cd desktopv3 && npm run build` (no frontend unit-test runner is configured).

**Interfaces:**
- `uploadProfilePicture(file)`, `removeProfilePicture()`, `fetchProfilePicture(version)`.
- `uploadChatPicture(chatId, file)`, `removeChatPicture(chatId)`, `fetchChatPicture(chatId, version)`.
- Upload helpers pass `FormData` and omit a manually supplied `Content-Type` so the browser sets the multipart boundary.
- Image fetch helpers return object URLs from authenticated `Blob` responses; callers revoke URLs when replaced/unmounted.

- [ ] **Step 1: Add API helper calls for all operations**

Implement `pictures.js` with the exact function names above and adapt `apiFetch` to avoid setting `Content-Type: application/json` when the body is `FormData`. Use the normal bearer token on all operations.

- [ ] **Step 2: Wire picture metadata and verify frontend build**

Map backend picture key/version fields into selected chat state and ensure the frontend build succeeds.

Run: `cd desktopv3 && npm run build`
Expected: PASS.

---

### Task 3: Profile controls and no-picture fallback in `/settings`

**Files:**
- Modify: `desktopv3/src/views/settings/Settings.vue` — profile picture preview, file selection/upload, removal, fallback, loading/error states.
- Modify: `desktopv3/src/api/requests/get_profile.js` or its caller — retrieve profile picture metadata already included in profile response.

**Interfaces:**
- Read the authenticated profile's display name and picture key/version.
- Render an image when present; otherwise render the first Unicode character of the display name on a deterministic color derived from stable user identity.
- Upload via `uploadProfilePicture(file)` and remove via `removeProfilePicture()`; refresh metadata/preview after success.

- [ ] **Step 1: Implement profile-picture UI and state**

Add accessible upload and remove controls in the profile settings panel, image preview, and fallback initial. Show remove only when a picture exists; announce failures and disable controls while an operation is in progress.

- [ ] **Step 2: Verify settings build**

Run: `cd desktopv3 && npm run build`
Expected: PASS.

---

### Task 4: Chat top-bar picture and hover controls

**Files:**
- Modify: `desktopv3/src/components/contentPanel.vue` — display selected chat picture/fallback in the top bar and reveal actions on hover/focus.
- Modify: `desktopv3/src/views/chat/Chat.vue` — pass selected chat metadata and refresh after picture mutations.
- Modify: `desktopv3/src/components/sidebar.vue` — expose full selected chat metadata to parent or update it after refresh.

**Interfaces:**
- `contentPanel` receives current user and selected chat information, including chat ID/name and picture key/version.
- Chat members can upload/remove via `uploadChatPicture(chatId, file)` / `removeChatPicture(chatId)`; backend is authoritative for membership.
- Chat fallback uses the chat name initial and a deterministic color derived from chat ID. With no selected chat, no chat picture actions are displayed.

- [ ] **Step 1: Implement top-bar picture and accessible hover controls**

Show the selected chat image or initial/color fallback. Hovering or keyboard-focusing the picture reveals upload/remove actions. Keep the actions within the top-bar picture area; hide remove if no picture exists. Refresh metadata on success and revoke stale object URLs.

- [ ] **Step 2: Verify frontend build and final backend tests**

Run: `cd desktopv3 && npm run build`
Expected: PASS.
Run: `cd server && cargo test`
Expected: PASS.
