# Chat details in the top bar

## Intent
Show the currently selected chat’s name and description in the frontend top bar, so users can identify the chat they are viewing. Leave room to add the chat picture later.

## Goals and non-goals
- Display the selected chat’s name and description in the existing top bar.
- Update the displayed details when the selected chat changes.
- Do not add the picture in this change.
- Do not change chat selection, message display, or desktop window controls.

## Constraints
- Build on the Vue frontend and existing top bar.
- Use the selected chat’s existing data; avoid an additional independent fetch in the header.

## Approaches
- **Pass selected chat details into the top bar (recommended):** the chat view supplies the selected chat’s name and description. Keeps the header in sync with selection and reuses existing data flow.
- **Fetch chat details in the top bar:** adds separate data loading and synchronization responsibilities to the header, so it is not preferred.

## Design
Keep the selected chat’s metadata in the chat view and pass the name and description to the top bar. Render them alongside the existing window controls and handle the no-chat-selected state without showing stale details. Keep the markup easy to extend with a picture later.
