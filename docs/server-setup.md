# Setup: Compiling the Server

This guide provides instructions on how to set up the development environment and compile the server yourself.

## Prerequisites

### System Requirements
- **Rust**: Install via [rustup](https://rustup.rs/).
- **Cargo** (Rust package manager): Comes with Rust installation.
- **Make/Ninja**: Build tools required for compilation.

### Operating System Dependencies

#### Linux (Ubuntu/Debian)
Ensure you have the following libraries installed:
```bash
sudo apt-get update
sudo apt-get install -y \
    build-essential \
    curl \
    python3 \
    python3-pip \
    libssl-dev \
    pkg-config
```

#### macOS
- Install Xcode Command Line Tools: `xcode-select --install`

#### Windows
- Ensure you have Visual Studio C++ Build Tools installed (if compiling Rust code).
- Python 3 is required for the test CLI.

## Installation

1. **Clone the Repository**
   ```bash
   git clone <repository-url>
   cd <repository-name>
   ```

2. **Verify Rust Installation**
   ```bash
   rustc --version
   cargo --version
   ```

3. **Check System Dependencies**
   For Linux:
   ```bash
   dpkg -l | grep gcc
   dpkg -l | grep make
   ```

4. **Python Testing Environment (Optional)**
   If you plan to run the CLI tests, create a Python virtual environment:
   ```bash
   python3 -m venv server/testing/venv
   source server/testing/venv/bin/activate
   pip install requests
   ```

## Building the Server

1. **Navigate to the Server Directory**
   ```bash
   cd server
   ```

2. **Compile the Server**
   ```bash
   cargo build --release
   ```

3. **Run the Server**
   For development:
   ```bash
   cargo run
   ```

4. **Build Profile**
   To compile with optimizations:
   ```bash
   cargo build --release
   ```

## Shortcuts
- **Binary Location**: The release binary will be in `server/target/release/aspm27_server`.
