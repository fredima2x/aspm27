# Profile and Chat Pictures — Design

## Intent
Let users add recognizable pictures to profiles and chats. Users can upload or remove their own profile picture in `/settings`. Any member of a chat can upload or remove that chat's picture by hovering over its picture in the chat's top bar.

## Goals
- Store image files on the server and keep stable image keys plus cache versions in SQLite.
- Provide authenticated upload, retrieval, and removal flows with image validation and bounded upload sizes.
- Enforce ownership for profile changes and chat membership for chat-picture changes.
- Show a profile initial on a stable, identity-derived color when no picture is set, including after removal.

## Non-goals
- External object storage/CDN, image editing, or changing message content.
- Putting chat-picture controls in `/settings`; chat-picture actions belong on the chat picture in the top bar.

## Approaches
- **SQLite image blobs:** simple single-store deployment, but grows the database and couples image delivery to DB reads.
- **Server-side image files with SQLite metadata (selected):** fits the existing avatar key/version columns and image/multipart dependencies; avoids large DB blobs. Requires filesystem lifecycle handling.

## Design
- Complete the existing avatar handler and add chat picture metadata to the chat schema/model.
- Write validated, normalized image files to a dedicated server-owned data directory using generated opaque keys, not client filenames. Track keys and increment versions on replacement/removal; serve images through API routes with appropriate content types and caching behavior.
- Use authenticated multipart uploads and remove actions. Profile routes operate only on the authenticated user's profile. Chat routes verify the caller is a member before mutation or retrieval.
- Extend profile/chat API results with picture URL/version metadata needed by the client.
- Add profile-picture controls to `/settings`. In the chat top bar, reveal chat-picture upload and removal actions on hover. Render a user initial on a deterministic color derived from the user's identity when profile picture metadata is absent. Use an analogous initial fallback for chats as a consistent UI choice.

## Constraints and implementation calls
- Keep existing Axum, SQLite, and image dependencies; do not add storage services or frontend dependencies.
- Bound file size and accepted formats; reject invalid image data rather than trusting the upload MIME type.
- Preserve old image files safely during replacement until the metadata update succeeds; clean up obsolete files after success where feasible.
- Existing database initialization uses `CREATE TABLE IF NOT EXISTS`; adding a chat column needs an upgrade path for already-created databases.
- Chat picture actions are available only when a chat is selected; with no selected chat, the top-bar picture and its hover actions are absent.
