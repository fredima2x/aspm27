# Architecture Documentation

This document provides a deep dive into the architectural decisions, design patterns, and technical implementation of ASPM27.

---

## Technology Stack Overview

### Frontend (Tauri + Vue)

```
┌─────────────────────────────────────────┐
│           Tauri Application              │
├─────────────────────────────────────────┤
│  Vite                                    │
│    ↓                                     │
│  Vue 3.x                                 │
│    - Composition API                     │
│    - TypeScript                          │
│    - Pinia (state management)            │
│    - Vue Router                          │
├─────────────────────────────────────────┤
│  Tauri Runtime                           │
│    - System tray                        │
│    - Native menus                       │
│    - File system access                 │
│    - Process communication               │
└─────────────────────────────────────────┘
```

### Backend (Rust + Tauri)

```
┌─────────────────────────────────────────┐
│  Tauri v2 Runtime                        │
├─────────────────────────────────────────┤
│  lib/desktopv3_lib                      │
│    ↓                                     │
│  Serde/JSON serialization               │
│  HTTP client                            │
│  Platform APIs                          │
└─────────────────────────────────────────┘
```

### Server (Rust)

```
┌─────────────────────────────────────────┐
│  Rust Backend Library                    │
├─────────────────────────────────────────┤
│  API Handlers                           │
│    ↓                                     │
│  WebSocket connections                  │
│    ↓                                     │
│  Database Layer                         │
│  Authentication                        │
└─────────────────────────────────────────┘
```

---

## Directory Structure Deep Dive

### Desktop Client (`desktopv3/`)

#### `src/` - Vue Frontend
- Components: UI building blocks
- Composables: Reusable logic functions
- Stores: State management with Pinia
- Router: Navigation configuration
- Assets: Images, fonts, media

#### `src-tauri/` - Tauri Backend
- Rust source code
- Platform-specific builds (windows, macos, linux)
- Tauri capabilities and permissions
- Build scripts

### Server (`server/`)

- Main application logic
- API endpoints
- WebSocket handlers
- Database connections
- Configuration files

---

## Design Patterns Used

### Frontend Patterns

1. **Composition Pattern**: Using Vue's composition API with composable functions
2. **Container/Presentational**: Separation of business logic and UI rendering
3. **Event Bus**: For component-to-component communication
4. **Observer Pattern**: Reactivity system for state changes

### Backend Patterns

1. **Handler Pattern**: Request handlers in Rust
2. **Builder Pattern**: Complex object construction
3. **Singleton Pattern**: Shared resources (database connections)
4. **Strategy Pattern**: Different algorithms for different use cases

---

## Data Flow

### User Action → UI Update

```
User clicks button
    ↓
Vue component emits event
    ↓
Store mutation triggered
    ↓
Pinia stores reactive update
    ↓
Component re-renders automatically
    ↓
Vite dev server hot-reload (development mode)
```

### Frontend → Backend Communication

```
1. User action in UI
2. Vue component fetches data
3. HTTP request to backend API
4. Backend processes request
5. JSON response sent back
6. Vue updates store and UI
7. WebSocket push for real-time updates (if applicable)
```

---

## Build Process

### Development Build

```bash
npm run dev  # Vite dev server
# → Live reload at localhost:1420
# → Fast compile for development
```

### Production Build

```bash
npm run build
# → Vite minifies and bundles
# → Creates optimized dist/ directory
# → Tauri packages everything into native binary
```

---

## Performance Considerations

### Frontend Optimizations

- **Lazy Loading**: Components loaded on-demand
- **Virtual Scrolling**: For long message lists
- **Memoization**: `computed()` for expensive calculations
- **Conditional Rendering**: Only render what's needed

### Backend Optimizations

- **Codegen Units = 1**: Single compilation unit for faster startup
- **LTO (Link Time Optimization)**: Cross-module optimizations
- **Strip Debug Symbols**: Reduce binary size in release builds

---

## State Management

```typescript
// Store structure example
stores/
├── user.ts           // User authentication & profile
├── messages.ts       // Message list & actions
├── rooms.ts          // Room/channels data
└── settings.ts       // App preferences
```

### Pinia Store Example

```typescript
// stores/messages.ts
import { defineStore } from 'pinia'

export const useMessagesStore = defineStore('messages', {
  state: () => ({
    messages: [] as Message[],
    currentRoom: null as Room | null,
  }),
  getters: {
    // Selectors for efficient data access
  },
  actions: {
    // Async actions for backend communication
  }
})
```

---

## API Layer Design

The application follows RESTful principles with optional WebSocket fallback.

### Request/Response Format

```json
{
  "type": "message",
  "payload": {
    "id": "uuid",
    "text": "Hello World",
    "senderId": "uuid",
    "timestamp": "2026-11-29T15:00:00Z"
  }
}
```

---

## Platform-Specific Features

### Windows
- Native installer via MSI
- Context menu integration
- File associations

### macOS
- App Store distribution ready
- Gatekeeper compliance
- Apple Silicon optimization

### Linux
- Flatpak/Snap support
- Wayland/X11 compatibility
- System tray icons

---

*This architecture documentation was last updated: November 29, 2026*
