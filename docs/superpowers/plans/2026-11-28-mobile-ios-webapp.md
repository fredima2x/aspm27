# Mobile and iOS Web App Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make the existing Vue application usable on phones and ready for iOS Home Screen installation.

**Architecture:** Keep the existing Vue chat view and components, adding narrow-screen navigation state at the chat view boundary and responsive/safe-area styles at the component and application levels. Complete the current web manifest and HTML metadata, using only project-owned icon assets.

**Tech Stack:** Vue 3, Vite, plain CSS, Web App Manifest.

**Spec:** `docs/superpowers/specs/2026-11-28-mobile-ios-webapp-design.md`

## Global Constraints

- Keep Vue/Vite and existing dependencies; add no dependency.
- Preserve desktop and Tauri behavior.
- Do not claim offline support or add service-worker caching.
- Maintain the existing visual identity and use project-owned icon artwork.

## Review Focus

- At mobile widths, the chat list must remain reachable from an open conversation (verify a back-to-list control is visible and functional).
- With no selected chat, the user must still be able to choose/create chats (verify list view remains visible).
- At iPhone viewport sizes, app content and composer must not be covered by safe areas or keyboard (inspect dynamic viewport/inset CSS and manually exercise where a device/emulator is available).
- On desktop, the sidebar and content remain side-by-side and Tauri header controls remain unaffected (build and inspect responsive breakpoint styles).
- Installation metadata must reference real assets, not missing icon paths (verify all manifest and HTML icon paths exist).

---

### Task 1: Mobile chat navigation

**Files:**
- Modify: `desktopv3/src/views/chat/Chat.vue`
- Modify: `desktopv3/src/components/sidebar.vue`
- Modify: `desktopv3/src/components/contentPanel.vue`

**Interfaces:**
- Chat view owns a mobile list/conversation state and passes a close/back action to the conversation panel.
- Sidebar emits its existing `select_chat` event; selection switches to the conversation on mobile.

- [x] Add a minimal test or testable verification for the list/conversation state behavior using the existing test setup; confirm selection opens conversation and back action returns to the list.
- [x] Run the targeted check and confirm it fails before implementation.
- [x] Implement mobile view switching and a labeled back-to-chats control; retain existing desktop grid behavior.
- [x] Verify the mobile state transitions and run `npm run build` from `desktopv3`.

### Task 2: iPhone viewport, safe areas, and touch behavior

**Files:**
- Modify: `desktopv3/src/App.vue`
- Modify: `desktopv3/src/assets/styles/general.css`
- Modify: `desktopv3/src/components/sidebar.vue`
- Modify: `desktopv3/src/components/contentPanel.vue`
- Modify: relevant dialog styles under `desktopv3/src/components/`

**Interfaces:**
- Global viewport/safe-area variables and sizing rules are consumed by chat layout and composer styles.

- [x] Inspect and record current sizing and touch rules for app shell, chat list, composer, and dialogs.
- [x] Replace mobile-sensitive fixed viewport assumptions with dynamic viewport sizing and safe-area-aware padding; preserve scroll ownership and ensure the composer remains accessible when the keyboard opens.
- [x] Set mobile form controls to at least 16px font size and interactive targets to comfortable touch dimensions; add visible keyboard focus styles.
- [x] Run `npm run build` from `desktopv3` and inspect at narrow phone and desktop viewport widths.

### Task 3: iOS Home Screen metadata and icons

**Files:**
- Modify: `desktopv3/index.html`
- Modify: `desktopv3/manifest.json`
- Create/modify: `desktopv3/public/` app icon assets, only using project-owned art.

**Interfaces:**
- HTML links to the web manifest, Apple touch icon, and iOS web-app metadata; manifest declares app name, start URL, display mode, theme/background colors, and existing valid icon paths.

- [x] Add checks or a manual verification list for manifest JSON validity and existence of every referenced icon asset.
- [x] Implement complete metadata and create suitable project-owned icon asset(s); correct the existing malformed favicon link while editing HTML.
- [x] Validate manifest parsing, icon paths, and run `npm run build` from `desktopv3`.

### Task 4: Final responsive review

**Files:**
- Test: `desktopv3` build and relevant existing tests.

- [x] Run the project's available tests and `npm run build` from `desktopv3`.
- [x] Review the final diff for unchanged desktop/Tauri behavior, real icon paths, keyboard focus, and narrow-width navigation.
