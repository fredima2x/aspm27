# Chat Details in the Top Bar Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Show the selected chat’s name and description in the existing frontend top bar, updating when the selection changes and clearing when none is selected.

**Architecture:** Chat metadata is currently owned by `sidebar.vue`, while `customHeader.vue` is rendered globally from `App.vue`. Have the sidebar emit the selected chat metadata, relay it through `Chat.vue` to `App.vue`, and pass it as props to the header. This reuses the existing metadata instead of fetching again in the header.

**Tech Stack:** Vue 3 (`<script setup>`), Vite.

**Spec:** `docs/superpowers/specs/2026-11-28-chat-details-in-top-bar-design.md`

## Global Constraints

- Show the selected chat’s name and description in the existing top bar.
- Update the displayed details when the selected chat changes.
- Do not add the picture in this change.
- Do not change chat selection, message display, or desktop window controls.
- Use the selected chat’s existing data; avoid an additional independent fetch in the header.

## Review Focus

- No selected chat: header must clear prior name and description rather than show stale metadata.
- Chat switching: header must show metadata belonging to the newly selected chat.
- Metadata refresh after editing: displayed values should reflect the updated chat data when the sidebar refreshes.
- Long descriptions: text must remain usable within the compact top bar without displacing window controls.
- No-chat/unknown selected ID: render a neutral empty state without throwing.

---

### Task 1: Relay selected chat metadata to the global header

**Files:**
- Modify: `desktopv3/src/components/sidebar.vue`
- Modify: `desktopv3/src/views/chat/Chat.vue`
- Modify: `desktopv3/src/App.vue`
- Modify: `desktopv3/src/components/customHeader.vue`

**Interfaces:**
- Sidebar emits `select_chat` with the existing chat ID, and an additional `chat_metadata` event carrying `{ chatName, chatDesc }` for a selected chat or `null` when there is no selected/known chat.
- `Chat.vue` relays the metadata event to `App.vue` as `chat_metadata`.
- `App.vue` owns the current metadata state and passes `chat-name` and `chat-desc` props to `customHeader.vue`.
- `customHeader.vue` renders these optional props alongside existing controls.

- [ ] **Step 1: Add the metadata event flow.** In `sidebar.vue`, emit selected chat metadata on selection and emit `null` on clearing selection. Ensure selecting from the persisted last-selected ID also resolves metadata once chats are loaded/refreshed. When `updateChat()` refreshes the list, re-emit metadata for the currently selected chat so edits are reflected.
- [ ] **Step 2: Relay metadata upward.** In `Chat.vue`, forward the sidebar’s `chat_metadata` event; in `App.vue`, handle it with reactive state and bind the two optional props to the global header.
- [ ] **Step 3: Render details in `customHeader.vue`.** Add optional `chat-name` and `chat-desc` props and display them in the bar. Keep the existing drag area and controls working; clamp overflow so long text does not cover the controls. Leave the metadata area empty when no chat is selected.
- [ ] **Step 4: Verify the frontend build.** Run `npm run build` from `desktopv3/`. Expected: Vite completes successfully with no Vue compilation errors.
- [ ] **Step 5: Review the change.** Confirm selection, no-selection, sidebar refresh/edit, and long-description behavior from the implementation; confirm existing desktop controls and chat/message behavior are unchanged.
