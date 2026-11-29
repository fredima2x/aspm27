# ASPM27 - GitHub Wiki

Welcome to the official wiki for ASPM27! This documentation provides comprehensive information about the application, its architecture, and how to use it.

---

## Table of Contents

- [About ASPM27](#about-aspm27)
- [Project Structure](#project-structure)
- [Installation & Setup](#installation--setup)
- [Architecture Overview](#architecture-overview)
- [Features](#features)
- [Development Guide](#development-guide)
- [API Reference](#api-reference)
- [Contributing](#contributing)
- [Troubleshooting](#troubleshooting)
- [Security Considerations](#security-considerations)

---

## About ASPM27

ASPM27 is a modern, sleek messenger application focused on simplicity, security, and speed. The project is in active development and serves as the foundation for a new chat provider.

### Key Principles

- **Simplicity**: Clean, intuitive interface
- **Security**: End-to-end encryption support
- **Speed**: Optimized performance with minimal latency
- **Cross-Platform**: Desktop client running on Windows, macOS, Linux

### Credits

- **Development**: [@fredima2x](https://github.com/fredima2x), [@hi_anton](https://github.com/hi_anton)
- **Idea & Concept**: [@fredima2x](https://github.com/fredima2x), [@hi_anton](https://github.com/hi_anton)
- **Design & Consulting**: @hi_anton's Dad
- **Testing & Feedback**: William K.

---

## Project Structure

```
aspm27/
├── docs/                      # Documentation files
│   ├── README.md             # Documentation index
│   ├── CONTRIBUTING.md       # Contribution guidelines
│   ├── SECURITY.md           # Security policies
│   ├── LICENSE               # License file
│   ├── WIKI.md              # This wiki documentation
│   ├── client-setup.md      # Desktop client setup guide
│   └── server-setup.md      # Server compilation guide
├── desktopv3/                # Desktop client (Tauri + Vue)
│   ├── src/                  # Frontend Vue components
│   ├── src-tauri/           # Tauri Rust backend
│   ├── package.json         # NPM dependencies
│   ├── vite.config.js       # Vite bundler config
│   └── tauri.conf.json      # Tauri app configuration
├── server/                   # Backend server
│   └── (Rust code)          # Server implementation
└── scripts/                  # Utility scripts
```

---

## Installation & Setup

### Quick Start Guide

1. **Clone the repository**
   ```bash
   git clone <repository-url>
   cd <repository-name>
   ```

2. **Set up dependencies** - See [Client Setup](./client-setup.md) and [Server Setup](./server-setup.md) for detailed instructions.

3. **Install frontend dependencies**
   ```bash
   cd desktopv3
   npm install
   ```

4. **Run in development mode**
   ```bash
   npm run tauri dev
   ```

5. **Build for production**
   ```bash
   npm run tauri build
   ```

---

## Architecture Overview

### Technology Stack

#### Frontend (Desktop Client)
- **Framework**: Vue.js 3.x
- **Router**: Vue Router 5.x
- **UI Library**: Custom components
- **State Management**: Vue's reactive system
- **Build Tool**: Vite
- **Desktop Framework**: Tauri 2.x

#### Backend (Rust)
- **Language**: Rust
- **Tauri Integration**: For desktop app capabilities
- **Web Technologies**: HTTP client for server communication
- **Serialization**: serde/serde_json

#### Server
- **Language**: Rust
- **Framework**: Custom implementation
- **Build System**: Cargo

### Application Flow

```
┌─────────────────┐
│   Desktop App   │
│   (Vue + Tauri) │
└────────┬────────┘
         │ HTTP/HTTPS
         │
         ▼
┌─────────────────┐
│     API Server  │
│    (Rust)       │
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│   Database      │
│   Storage       │
└─────────────────┘
```

---

## Features

### Current Features

- [ ] User authentication and session management
- [ ] Real-time chat messaging
- [ ] Private/public message rooms
- [ ] File sharing (images, documents)
- [ ] Message reactions/emoji support
- [ ] Rich text formatting
- [ ] Dark/Light mode theming
- [ ] Responsive design

### Planned Features

- End-to-end encryption
- Voice and video calls
- Screen sharing
- Desktop notifications
- Mobile app (iOS/Android)
- Self-hosted instances

---

## Development Guide

### Frontend Development

#### Setting Up the Dev Environment

1. Navigate to `desktopv3` directory
2. Run `npm install` to install dependencies
3. Start development server: `npm run tauri dev`

#### Component Structure

The frontend uses Vue 3 with Composition API:

```vue
<!-- Example component structure -->
<template>
  <div class="component">
    <!-- Template content -->
  </div>
</template>

<script setup lang="ts">
// Script setup with TypeScript
import { ref, computed } from 'vue'
// Component logic
</script>

<style scoped>
/* Scoped styles */
</style>
```

#### Available Commands

| Command | Description |
|---------|-------------|
| `npm run dev` | Start Vite dev server |
| `npm run build` | Build for production |
| `npm run preview` | Preview production build |
| `npm run tauri` | Run Tauri commands |

#### Hot Reload

The development server supports hot module replacement (HMR), allowing instant updates to the UI during development.

### Backend Development

#### Rust Package Structure

- Main library: `desktopv3_lib`
- Platform-specific code in separate modules
- API endpoints defined via HTTP plugin

#### Building Server Components

```bash
cd server
cargo build --release
```

---

## API Reference

### REST Endpoints

The application uses standard RESTful APIs for backend communication.

#### Authentication

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/auth/login` | User login |
| POST | `/auth/logout` | User logout |
| GET | `/auth/me` | Get current user info |

#### Messages

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/messages` | List all messages |
| POST | `/messages` | Create new message |
| PUT | `/messages/:id` | Update message |
| DELETE | `/messages/:id` | Delete message |

#### Users

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/users` | List users |
| POST | `/users` | Create user |
| PUT | `/users/:id` | Update user |

### WebSocket Connections

Real-time messaging is handled via WebSocket connections.

```javascript
// Example connection setup
const socket = new WebSocket('ws://localhost:8080')

socket.onmessage = (event) => {
  const data = JSON.parse(event.data)
  // Handle incoming message
}
```

---

## Contributing

Thank you for your interest in contributing to ASPM27! Please read our contribution guidelines before making changes.

### How to Contribute

1. Fork the repository
2. Create a feature branch: `git checkout -b feature/your-feature`
3. Make your changes following code style guidelines
4. Write or update tests
5. Commit with clear messages
6. Push and open a Pull Request

See [CONTRIBUTING.md](./CONTRIBUTING.md) for detailed guidelines.

### Code Style Guidelines

- Use TypeScript strictly typed interfaces
- Keep components small and focused
- Prefer composition over inheritance
- Write meaningful commit messages
- Test your changes thoroughly

---

## Troubleshooting

### Common Issues

#### Build Errors

**Issue**: `npm install` fails with permission errors

**Solution**:
```bash
npm config set prefix=~/.npm
export PATH=$HOME/.npm/bin:$PATH
npm install --global npm
```

#### Tauri Compilation Fails

**Issue**: Missing Rust toolchain or dependencies

**Solution**:
```bash
# Update Rust
rustup update
cargo clean
cargo build --release

# For Linux systems
sudo apt-get install libgtk-3-dev libwebkit2gtk-4.0-dev
```

#### Port Already in Use

**Issue**: Dev server fails to start due to port conflict

**Solution**: Change the port in `vite.config.js` or use environment variable:
```bash
PORT=1420 npm run dev
```

### Debug Mode

Enable Vite's debug mode for detailed error messages:
```bash
VITE_DEBUG=true npm run dev
```

---

## Security Considerations

### Best Practices

- Never commit secrets or API keys
- Use environment variables for sensitive data
- Regular dependency audits with `npm audit`
- Keep dependencies up to date
- Follow secure coding practices in Rust and JavaScript

### Encryption

- All user communications are encrypted in transit
- Future plans include end-to-end encryption
- Keys managed securely via Tauri's capabilities system

### Security Audit

For security vulnerabilities, please follow the process in [SECURITY.md](./SECURITY.md).

---

## Version History

| Version | Release Date | Changes |
|---------|--------------|---------|
| 0.1.0   | YYYY-MM-DD   | Initial release |
| 0.2.0   | YYYY-MM-DD   | Added features X, Y |
| 0.3.0   | Current      | Desktop client v2 build |

---

## Getting Help

- **Issues**: Open an issue on GitHub for bugs and feature requests
- **Discussions**: Use discussions for questions and ideas
- **Email**: Contact the development team at [email@example.com]

---

## License

This project is licensed under the terms in [LICENSE](./LICENSE).

---

*Last Updated: November 29, 2026*
