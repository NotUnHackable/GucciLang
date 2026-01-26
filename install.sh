#!/bin/bash
# GucciLang Installer - One-liner installation script
# Usage: curl -fsSL https://raw.githubusercontent.com/NotUnHackable/GucciLang/main/install.sh | bash

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
MAGENTA='\033[0;35m'
NC='\033[0m' # No Color

echo -e "${MAGENTA}🔥 GucciLang Installer${NC}"
echo ""

# Detect OS and architecture
OS=""
ARCH=""

detect_os() {
    case "$(uname -s)" in
        Linux*)     OS="linux";;
        Darwin*)    OS="macos";;
        CYGWIN*|MINGW*|MSYS*) OS="windows";;
        *)          echo -e "${RED}Unsupported operating system${NC}"; exit 1;;
    esac
}

detect_arch() {
    case "$(uname -m)" in
        x86_64|amd64)  ARCH="x86_64";;
        aarch64|arm64) ARCH="aarch64";;
        *)             echo -e "${RED}Unsupported architecture: $(uname -m)${NC}"; exit 1;;
    esac
}

detect_os
detect_arch

echo -e "${BLUE}Detected: ${OS}-${ARCH}${NC}"

# Determine the download URL based on OS and architecture
VERSION="latest"
BASE_URL="https://github.com/NotUnHackable/GucciLang/releases/${VERSION}/download"

if [ "$OS" = "windows" ]; then
    BINARY_NAME="gucci-windows-${ARCH}.exe"
    INSTALL_PATH="$HOME/.guccilang/bin"
    BINARY_PATH="${INSTALL_PATH}/gucci.exe"
elif [ "$OS" = "macos" ]; then
    BINARY_NAME="gucci-macos-${ARCH}"
    INSTALL_PATH="$HOME/.guccilang/bin"
    BINARY_PATH="${INSTALL_PATH}/gucci"
else
    BINARY_NAME="gucci-linux-${ARCH}"
    INSTALL_PATH="$HOME/.guccilang/bin"
    BINARY_PATH="${INSTALL_PATH}/gucci"
fi

DOWNLOAD_URL="${BASE_URL}/${BINARY_NAME}"

# Create install directory
echo -e "${BLUE}Creating install directory...${NC}"
mkdir -p "$INSTALL_PATH"

# Download the binary
echo -e "${BLUE}Downloading GucciLang...${NC}"
if command -v curl &> /dev/null; then
    curl -fsSL "$DOWNLOAD_URL" -o "$BINARY_PATH" 2>/dev/null || {
        echo -e "${YELLOW}Note: Could not download pre-built binary.${NC}"
        echo -e "${BLUE}Building from source...${NC}"
        
        # Check for Rust/Cargo
        if ! command -v cargo &> /dev/null; then
            echo -e "${BLUE}Installing Rust...${NC}"
            curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
            source "$HOME/.cargo/env"
        fi
        
        # Clone and build
        TEMP_DIR=$(mktemp -d)
        cd "$TEMP_DIR"
        git clone --depth 1 https://github.com/NotUnHackable/GucciLang.git
        cd GucciLang/rust-src
        cargo build --release
        cp target/release/gucci "$BINARY_PATH"
        cd /
        rm -rf "$TEMP_DIR"
    }
elif command -v wget &> /dev/null; then
    wget -q "$DOWNLOAD_URL" -O "$BINARY_PATH" 2>/dev/null || {
        echo -e "${RED}Failed to download GucciLang${NC}"
        echo -e "${YELLOW}Please try building from source:${NC}"
        echo "  git clone https://github.com/NotUnHackable/GucciLang.git"
        echo "  cd GucciLang/rust-src"
        echo "  cargo build --release"
        exit 1
    }
else
    echo -e "${RED}Neither curl nor wget found. Please install one of them.${NC}"
    exit 1
fi

# Make binary executable
chmod +x "$BINARY_PATH"

# Add to PATH
SHELL_CONFIG=""
if [ -n "$ZSH_VERSION" ]; then
    SHELL_CONFIG="$HOME/.zshrc"
elif [ -n "$BASH_VERSION" ]; then
    SHELL_CONFIG="$HOME/.bashrc"
fi

PATH_LINE="export PATH=\"\$HOME/.guccilang/bin:\$PATH\""

if [ -n "$SHELL_CONFIG" ] && [ -f "$SHELL_CONFIG" ]; then
    if ! grep -q ".guccilang/bin" "$SHELL_CONFIG"; then
        echo "" >> "$SHELL_CONFIG"
        echo "# GucciLang" >> "$SHELL_CONFIG"
        echo "$PATH_LINE" >> "$SHELL_CONFIG"
        echo -e "${GREEN}Added GucciLang to PATH in $SHELL_CONFIG${NC}"
    fi
fi

# Also add to .profile for login shells
if [ -f "$HOME/.profile" ]; then
    if ! grep -q ".guccilang/bin" "$HOME/.profile"; then
        echo "" >> "$HOME/.profile"
        echo "# GucciLang" >> "$HOME/.profile"
        echo "$PATH_LINE" >> "$HOME/.profile"
    fi
fi

echo ""
echo -e "${GREEN}✨ GucciLang installed successfully!${NC}"
echo ""
echo -e "To start using GucciLang, either:"
echo -e "  1. Restart your terminal, or"
echo -e "  2. Run: ${BLUE}source $SHELL_CONFIG${NC}"
echo ""
echo -e "Try it out:"
echo -e "  ${YELLOW}gucci --help${NC}"
echo -e "  ${YELLOW}gucci repl${NC}"
echo ""
echo -e "${MAGENTA}Happy coding! 🔥${NC}"
