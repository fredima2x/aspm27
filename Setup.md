# Setup: Compiling the Desktop Client

This guide provides instructions on how to set up the development environment and compile the desktop client yourself.

## Prerequisites

### System Requirements
- **Rust**: Install via [rustup](https://rustup.rs/).
- **Node.js**: Install via [nodejs.org](https://nodejs.org/) (LTS version recommended).
- **npm**: Included with Node.js.

### Operating System Dependencies

#### Linux (Ubuntu/Debian)
Ensure you have the following libraries installed:
```bash
sudo apt-get update
sudo apt-get install -y \
    libgtk-3-dev \
    libwebkit2gtk-4.0-dev \
    libayatat-6.0-dev \
    libssl-dev \
    build-essential \
    curl \
    wget \
    libxcb-composite0-dev \
    libxcb-iccc-dev \
    libxcb-render0-dev \
    libxcb-xinerama0-dev \
    libxcb-xkb-dev \
    libxkbcommon-dev \
    libxkbcommonx11-dev \
    libdbus-1-dev \
    libgtk-3-dev \
    libwebkit2gtk-4.0-dev
```

#### macOS
- Install Xcode Command Line Tools: `xcode-select --install`

#### Windows
- Install [Visual Studio C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/).
- Ensure "Desktop development with C++" is selected.

## Installation

1. **Clone the Repository**
   ```bash
   git clone <repository-url>
   cd <repository-name>
   ```

2. **Install Frontend Dependencies**
   Navigate to the `desktopv3` directory and install the necessary packages:
   ```bash
   cd desktopv3
   npm install
   ```

3. **Build the Desktop Client**
   You can now build the application using the Tauri CLI.

   ### Development Mode
   To run the application in development mode with hot reloading:
   ```bash
   npm run tauri dev
   ```

   ### Production Build
   To compile the final production bundle:
   ```bash
   npm run tauri build
   ```

## Troubleshooting

- **Rust Compilation Errors**: Ensure you have the latest version of Rust installed (`rustup update`).
- **Missing Libraries (Linux)**: Double-check that all `libgtk` and `libwebkit` dependencies are correctly installed.
- **Node Version**: If you encounter issues with `npm install`, try using Node.js LTS (v18+ or v20+).

## Shortcuts
- **Build Directory**: The final binaries will be located in `desktopv3/src-tauri/target/release/`.
