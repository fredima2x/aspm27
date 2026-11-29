# API Reference Guide

This guide documents all public APIs available in the ASPM27 application, including REST endpoints and WebSocket interfaces.

---

## Authentication Endpoints

### Login

```http
POST /api/auth/login
Content-Type: application/json
Authorization: Basic <base64-credentials>
```

**Request Body:**
```json
{
  "username": "user@example.com",
  "password": "securepassword"
}
```

**Response:**
```json
{
  "success": true,
  "data": {
    "token": "eyJhbGciOiJIUzI1NiIs...",
    "user": {
      "id": "uuid-here",
      "username": "user@example.com",
      "display_name": "User Name",
      "avatar": "https://example.com/avatar.png"
    }
  }
}
```

### Logout

```http
POST /api/auth/logout
Authorization: Bearer <token>
```

**Response:**
```json
{
  "success": true,
  "message": "Logged out successfully"
}
```

---

## User Management Endpoints

### Get Current User

```http
GET /api/users/me
Authorization: Bearer <token>
```

**Response:**
```json
{
  "id": "uuid-here",
  "username": "user@example.com",
  "display_name": "User Name",
  "avatar_url": "https://example.com/avatar.png",
  "created_at": "2026-01-01T00:00:00Z"
}
```

### List All Users

```http
GET /api/users
Authorization: Bearer <token>
Query Parameters:
  - page: integer (default: 1)
  - per_page: integer (default: 20, max: 100)
  - sort_by: string ("name", "created_at")
  - order: string ("asc", "desc")
```

**Response:**
```json
{
  "users": [
    {
      "id": "uuid-here",
      "username": "user@example.com",
      "display_name": "User Name"
    }
  ],
  "pagination": {
    "total": 50,
    "page": 1,
    "per_page": 20,
    "pages": 3
  }
}
```

---

## Message Endpoints

### List Messages in Room

```http
GET /api/rooms/{roomId}/messages
Authorization: Bearer <token>
Query Parameters:
  - limit: integer (default: 50)
  - before: timestamp (for pagination)
  - after: timestamp (for pagination)
```

**Response:**
```json
{
  "messages": [
    {
      "id": "uuid-here",
      "text": "Hello everyone!",
      "sender_id": "uuid-sender",
      "timestamp": "2026-11-29T15:00:00Z",
      "edited": false,
      "reactions": {
        "👍": 3,
        "❤️": 1
      }
    }
  ]
}
```

### Send Message

```http
POST /api/rooms/{roomId}/messages
Authorization: Bearer <token>
Content-Type: application/json
```

**Request Body:**
```json
{
  "text": "Hello World",
  "attachments": [
    {
      "type": "image/png",
      "data": "base64-encoded-data"
    }
  ]
}
```

### Update Message

```http
PUT /api/messages/{messageId}
Authorization: Bearer <token>
Content-Type: application/json
```

**Request Body:**
```json
{
  "text": "Updated message text"
}
```

---

## WebSocket Events

### Connection Setup

```javascript
const socket = new WebSocket('ws://localhost:8080')

socket.onopen = () => {
  // Connect to the room
  socket.send(JSON.stringify({
    type: 'join-room',
    roomId: 'room-id'
  }))
}
```

### Event Types

#### Incoming Events

| Event Type | Payload Structure | Description |
|------------|-------------------|-------------|
| `message:new` | `{ message }` | New message received |
| `user:update` | `{ userId, updates }` | User info changed |
| `room:joined` | `{ roomId }` | Joined a new room |
| `reaction` | `{ messageId, emoji, user }` | Added to reactions |

#### Outgoing Events

| Event Type | Payload Structure | Description |
|------------|-------------------|-------------|
| `message` | `{ text, roomId }` | Send message |
| `react` | `{ messageId, emoji }` | Add reaction |
| `typing` | `{ roomId, typing: true/false }` | Typing indicator |

---

## Error Handling

All API endpoints use a consistent error format:

```json
{
  "error": {
    "code": "ERROR_CODE",
    "message": "Human-readable message",
    "status": 400,
    "details": {}
  }
}
```

### Common Error Codes

| Code | HTTP Status | Description |
|------|-------------|-------------|
| `UNAUTHORIZED` | 401 | Invalid or missing token |
| `FORBIDDEN` | 403 | Insufficient permissions |
| `NOT_FOUND` | 404 | Resource doesn't exist |
| `INVALID_INPUT` | 422 | Bad request data |
| `RATE_LIMITED` | 429 | Too many requests |

---

## Rate Limiting

- **Authentication endpoints**: 10 requests/minute per IP
- **Message endpoints**: 30 requests/minute per user
- **WebSocket connections**: 5 concurrent per user

Rate limit headers included in responses:
```
X-RateLimit-Limit: 60
X-RateLimit-Remaining: 42
Retry-After: 30
```

---

*Last Updated: November 29, 2026*
