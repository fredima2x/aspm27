# ASPM27 - Modern Messenger Application

<div align="center">

![Version](https://img.shields.io/badge/version-0.3.0-blue.svg)
![License](https://img.shields.io/badge/license-MIT-green.svg)
[![Build Status](https://img.shields.io/badge/build-passing-brightgreen)](#setup)

</div>

<div align="center">

A slick, modern messenger with focus on simplicity, security and speed. The project is in active development and serves as the base for a new Chat-Provider.

</div>

---

## 🌟 Features

- ✨ **Simple & Intuitive**: Clean, distraction-free interface
- 🔒 **Secure**: Built with security in mind (E2E encryption planned)
- ⚡ **Fast**: Optimized performance with minimal latency
- 🖥️ **Cross-Platform**: Desktop client for Windows, macOS, Linux
- 📱 **Responsive**: Adapts to different screen sizes

---

## 📋 Table of Contents

- [Quick Start](#quick-start)
- [Project Structure](#project-structure)
- [Technology Stack](#technology-stack)
- [Documentation](#documentation)
- [Installation](#installation)
- [Running the App](#running-the-app)
- [Building from Source](#building-from-source)
- [Development](#development)
- [Contributing](#contributing)
- [License](#license)

---

## 🚀 Quick Start

### Install Dependencies

```bash
# Clone the repository
git clone <repository-url>
cd <repository-name>

# Install Node.js dependencies
cd desktopv3
npm install
```

### Run in Development

```bash
npm run tauri dev
```

The app will be available at `http://localhost:1420`

---

## 🏗️ Project Structure

```
aspm27/
├── docs/                      # Documentation files
│   ├── README.md             # Main documentation index
│   ├── CONTRIBUTING.md       # Contribution guidelines
│   ├── SECURITY.md           # Security policies
│   ├── WIKI.md              # Comprehensive wiki
│   ├── client-setup.md      # Desktop client setup guide
│   └── server-setup.md      # Server compilation guide
├── desktopv3/                # Desktop client (Tauri + Vue)
│   ├── src/                  # Frontend Vue components
│   ├── src-tauri/           # Tauri Rust backend
│   ├── package.json         # NPM dependencies
│   └── vite.config.js       # Vite bundler config
├── server/                   # Backend server (Rust)
└── scripts/                  # Utility scripts
```

---

## 🛠️ Technology Stack

### Frontend
- **Vue 3.5+** - Reactive component framework
- **Vue Router 5.2** - Client-side routing
- **Vite** - Fast build tool and dev server
- **TypeScript** - Type-safe development

### Desktop Runtime
- **Tauri v2** - Build lightweight desktop apps
- System APIs via Rust backend

### Backend
- **Rust** - Safe, performant systems language
- **Cargo** - Package manager and build system
- **Serde** - Serialization/deserialization

---

## 📚 Documentation

| File | Description |
|------|-------------|
| [`docs/README.md`](./docs/README.md) | Documentation index |
| [`docs/WIKI.md`](./docs/WIKI.md) | Comprehensive wiki with all topics |
| [`docs/WIKI-ARCHITECTURE.md`](./docs/WIKI-ARCHITECTURE.md) | Deep dive into architecture |
| [`docs/WIKI-API.md`](./docs/WIKI-API.md) | API reference and WebSocket events |
| [`docs/client-setup.md`](./docs/client-setup.md) | Desktop client installation guide |
| [`docs/server-setup.md`](./docs/server-setup.md) | Server compilation guide |
| [`docs/CONTRIBUTING.md`](./docs/CONTRIBUTING.md) | How to contribute |
| [`docs/SECURITY.md`](./docs/SECURITY.md) | Security policies |

---

## 📦 Installation

### Prerequisites

- **Rust** [Install via rustup](https://rustup.rs/)
- **Node.js** (LTS version recommended)
- **npm** - Comes with Node.js

### System Dependencies

#### Linux (Ubuntu/Debian)

```bash
sudo apt-get update
sudo apt-get install -y \
    libgtk-3-dev \
    libwebkit2gtk-4.0-dev \
    build-essential \
    curl \
    pkg-config \
    libssl-dev
```

#### macOS

```bash
xcode-select --install
```

#### Windows

- Install [Visual Studio C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)
- Select "Desktop development with C++"

---

## 🎯 Running the App

### Development Mode

```bash
cd desktopv3
npm run tauri dev
```

This will:
1. Start a Vite dev server at `http://localhost:1420`
2. Enable hot-reload for instant UI updates
3. Show Tauri window in native app

### Production Build

```bash
cd desktopv3
npm run tauri build
```

The built application will be located in `src-tauri/target/release/bundle/`

---

## 🔨 Building from Source

### Clone Repository

```bash
git clone https://github.com/fredima2x/aspm27.git
cd aspm27
```

### Install Dependencies

```bash
# Frontend dependencies
cd desktopv3
npm install

# Rust is already installed (if not, use: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh)
```

### Build

```bash
# Development build
npm run tauri dev

# Production build
npm run tauri build
```

---

## 🎨 Development Tips

### Hot Module Replacement (HMR)

Changes to frontend code automatically reload in the browser. Tauri's backend recompiles on:
- Source file changes
- Build configuration updates
- Platform-specific builds

### Useful Commands

| Command | Description |
|---------|-------------|
| `npm run dev` | Start Vite dev server |
| `npm run build` | Create production frontend bundle |
| `npm run tauri dev` | Full Tauri app with hot-reload |
| `npm run tauri build` | Build native application |
| `npm run preview` | Preview production build |

### Code Organization

- **Frontend**: Components in `src/components/`, stores in `src/stores/`, composables in `src/composables/`
- **Rust Backend**: Platform code in `src-tauri/src/`, Tauri config in `tauri.conf.json`

---

## 🤝 Contributing

Contributions are welcome! Here's how to get involved:

1. **Fork** the repository
2. Create a feature branch: `git checkout -b feature/amazing-feature`
3. Make your changes following existing code style
4. Write tests and update documentation
5. Commit with clear messages (e.g., `fix: resolve crash in parser`)
6. Push and open a Pull Request

See [`CONTRIBUTING.md`](./docs/CONTRIBUTING.md) for detailed guidelines.

---

## 📜 License

This project is licensed under the MIT license - see the [LICENSE](./docs/LICENSE) file for details.

---

## 🙏 Credits

- **Development**: [@fredima2x](https://github.com/fredima2x), [@hi_anton](https://github.com/hi_anton)
- **Idea & Concept**: [@fredima2x](https://github.com/fredima2x), [@hi_anton](https://github.com/hi_anton)
- **Design & Consulting**: @hi_anton's Dad
- **Testing & Feedback**: William K.
- **Thanks to**: Everyone who provides feedback, tests, or contributes! ❤️

---

<div align="center">

*Note: This project is in active development (v0.3.0) and not yet production-ready.*

</div>
