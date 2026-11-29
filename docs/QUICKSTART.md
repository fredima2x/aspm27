# Quick Start Guide

Get ASPM27 up and running in minutes with this quick start guide.

---

## 5-Minute Setup

### Step 1: Install Prerequisites

**On Linux:**
```bash
sudo apt-get update
sudo apt-get install -y libgtk-3-dev libwebkit2gtk-4.0-dev build-essential curl pkg-config
```

**On macOS:**
```bash
xcode-select --install
brew install webkit2gtk
```

**On Windows:**
- Install [Rust](https://rustup.rs/) and [Node.js LTS](https://nodejs.org/)
- Install Visual Studio C++ Build Tools

### Step 2: Clone and Install

```bash
git clone <repository-url>
cd aspm27/desktopv3
npm install
```

### Step 3: Run the App

```bash
npm run tauri dev
```

Done! The app is running. Visit `http://localhost:1420` to use it.

---

## Full Setup Guide

If you need a more comprehensive setup, refer to:
- [Client Setup Guide](./client-setup.md) - Complete desktop client instructions
- [Server Setup Guide](./server-setup.md) - Server compilation details

---

## Common Commands

### Development Workflow

| Command | What it does |
|---------|---------------|
| `npm run dev` | Start frontend dev server only |
| `npm run tauri dev` | Full app with hot-reload (recommended for development) |
| `npm run build` | Bundle frontend for production |
| `npm run tauri build` | Build complete desktop application |

### Useful Scripts

```bash
# Check dependencies are installed
npm list --depth=0

# Clean previous builds
cargo clean        # Rust
rm -rf target/     # Node (optional, rm is dangerous on Mac/Linux)

# Install dependencies fresh
npm install

# View logs in development
npm run dev 2>&1 | tail -f
```

---

## Troubleshooting Quick Fixes

### Issue: Port already in use

**Fix:** Change the port or kill the process using it:
```bash
# Find what's using port 1420
lsof -i :1420

# Kill it (replace PID with actual number)
kill -9 <PID>
```

### Issue: Build fails due to missing libraries (Linux)

**Fix:** Install all dependencies:
```bash
sudo apt-get install libgtk-3-dev libwebkit2gtk-4.0-dev \
    libayatat-6.0-dev libssl-dev build-essential curl wget
```

### Issue: `npm install` fails with EACCES permissions

**Fix:** Configure npm to use global prefix or fix permissions:
```bash
sudo chown -R $(whoami) ~/.npm
npm install
```

### Issue: Tauri not finding system libraries

**Fix:** On Linux, ensure Wayland is compatible or switch to X11 if needed. Also verify libgtk installation.

---

## Next Steps After Setup

Once you have the app running:

1. **Explore the features** - Test chat, file sharing, room creation
2. **Read the documentation** - Check [`docs/`](../docs/) for API references and architecture deep-dives
3. **Start developing** - Make changes to code in `desktopv3/src/`
4. **Build production version** - Run `npm run tauri build`

---

## Getting Help

If you encounter issues:

1. Check the [Troubleshooting](./WIKI.md#troubleshooting) section
2. Review recent [issues](../../issues) on GitHub
3. Start a [discussion](../../discussions) for questions
4. Open an issue for bugs

---

*Quick Start Guide - Last updated: November 29, 2026*
