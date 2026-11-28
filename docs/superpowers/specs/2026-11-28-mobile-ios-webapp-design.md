# Mobile and iOS Web App Design

## Intent
Make the existing Vue app comfortable and reliable to use on phones, especially when saved to an iPhone Home Screen. Keep its current visual identity and desktop/Tauri behavior.

## Goals
- Make chat list and conversation usable on narrow screens, with a clear way to move between them.
- Respect iPhone safe areas and changing browser viewport/keyboard dimensions.
- Improve touch target sizes, scrolling, and text input behavior on mobile.
- Complete the existing manifest and add appropriate iOS web-app metadata and app icon assets where available.

## Non-goals
- Native iOS application or a framework rewrite.
- Offline chat or service-worker caching.
- Redesigning product functionality or changing the established color theme.

## Approaches
1. Responsive-only: fix layouts without install metadata; rejected because the request includes iOS web-app use.
2. Responsive iOS-ready web app (chosen): adapt existing Vue screens and styles for mobile, make chat list/conversation navigation explicit, support safe areas and the mobile keyboard, and complete install metadata without new dependencies.
3. Native wrapper: rejected because this is already a browser app and the request is for an iOS web app.

## Design
Use the existing chat view and sidebar/content components. At mobile widths, show either the chat list or selected conversation, with a visible control to return to the list; preserve the existing side-by-side desktop layout. Use dynamic viewport sizing with safe-area-aware insets and keep the composer usable when the iOS keyboard is open. Set mobile controls and fields to comfortable touch sizes and prevent iOS input zoom. Add standard manifest fields and iOS Home Screen metadata; provide icon assets only from project-owned artwork or a deliberate generated app mark, never reference missing files. Do not add offline guarantees.

## Constraints and acceptance
- Keep Vue/Vite and current dependencies; no new dependency is required.
- Preserve existing desktop and Tauri behavior.
- Test build and inspect behavior at narrow mobile and desktop widths; automated checks should cover metadata and mobile navigation where the existing test setup permits.
