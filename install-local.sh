#!/bin/bash
# GucciLang Local Installer - Install from current directory
# Usage: ./install-local.sh

set -e

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
MAGENTA='\033[0;35m'
CYAN='\033[0;36m'
NC='\033[0m'

INSTALL_DIR="$HOME/.guccilang"
BIN_DIR="$INSTALL_DIR/bin"

print_banner() {
    echo -e "${MAGENTA}"
    echo "   ██████╗ ██╗   ██╗ ██████╗ ██████╗██╗██╗      █████╗ ███╗   ██╗ ██████╗ "
    echo "  ██╔════╝ ██║   ██║██╔════╝██╔════╝██║██║     ██╔══██╗████╗  ██║██╔════╝ "
    echo "  ██║  ███╗██║   ██║██║     ██║     ██║██║     ███████║██╔██╗ ██║██║  ███╗"
    echo "  ██║   ██║██║   ██║██║     ██║     ██║██║     ██╔══██║██║╚██╗██║██║   ██║"
    echo "  ╚██████╔╝╚██████╔╝╚██████╗╚██████╗██║███████╗██║  ██║██║ ╚████║╚██████╔╝"
    echo "   ╚═════╝  ╚═════╝  ╚═════╝ ╚═════╝╚═╝╚══════╝╚═╝  ╚═╝╚═╝  ╚═══╝ ╚═════╝ "
    echo -e "${NC}"
    echo -e "${CYAN}Write less. Fuse everything. Run fast.${NC}"
    echo ""
    echo -e "${YELLOW}Installing from local directory...${NC}"
    echo ""
}

log_info() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

log_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

command_exists() {
    command -v "$1" >/dev/null 2>&1
}

setup_shell() {
    local shell_config=""
    local shell_name=""
    
    if [ -n "$ZSH_VERSION" ] || [ "$SHELL" = "/bin/zsh" ] || [ "$SHELL" = "/usr/bin/zsh" ]; then
        shell_config="$HOME/.zshrc"
        shell_name="zsh"
    elif [ -n "$BASH_VERSION" ] || [ "$SHELL" = "/bin/bash" ] || [ "$SHELL" = "/usr/bin/bash" ]; then
        shell_config="$HOME/.bashrc"
        shell_name="bash"
    elif [ "$SHELL" = "/bin/fish" ] || [ "$SHELL" = "/usr/bin/fish" ]; then
        shell_config="$HOME/.config/fish/config.fish"
        shell_name="fish"
    fi
    
    local path_line='export PATH="$HOME/.guccilang/bin:$PATH"'
    local fish_path_line='set -gx PATH $HOME/.guccilang/bin $PATH'
    
    if [ -n "$shell_config" ]; then
        if [ ! -f "$shell_config" ]; then
            touch "$shell_config"
        fi
        
        if ! grep -q ".guccilang/bin" "$shell_config" 2>/dev/null; then
            echo "" >> "$shell_config"
            echo "# GucciLang" >> "$shell_config"
            if [ "$shell_name" = "fish" ]; then
                echo "$fish_path_line" >> "$shell_config"
            else
                echo "$path_line" >> "$shell_config"
            fi
            log_success "Added GucciLang to PATH in $shell_config"
        fi
    fi
    
    if [ -f "$HOME/.profile" ]; then
        if ! grep -q ".guccilang/bin" "$HOME/.profile" 2>/dev/null; then
            echo "" >> "$HOME/.profile"
            echo "# GucciLang" >> "$HOME/.profile"
            echo "$path_line" >> "$HOME/.profile"
        fi
    fi
    
    echo "$shell_config"
}

main() {
    print_banner
    
    # Get the directory where this script is located
    SCRIPT_DIR="$( cd "$( dirname "${BASH_SOURCE[0]}" )" && pwd )"
    
    log_info "Installing from: $SCRIPT_DIR"
    
    # Check if we're in a GucciLang directory
    if [ ! -f "$SCRIPT_DIR/package.json" ] || ! grep -q "guccilang" "$SCRIPT_DIR/package.json"; then
        log_error "This doesn't appear to be a GucciLang directory"
        log_error "Please run this script from the GucciLang project root"
        exit 1
    fi
    
    # Check for Node.js
    if ! command_exists node; then
        log_error "Node.js not found. Please install Node.js first:"
        echo ""
        echo "  Visit: https://nodejs.org/"
        echo "  Or use your package manager:"
        echo "    - Arch: sudo pacman -S nodejs npm"
        echo "    - Ubuntu/Debian: sudo apt install nodejs npm"
        echo "    - Fedora: sudo dnf install nodejs npm"
        echo "    - macOS: brew install node"
        exit 1
    fi
    
    log_info "Node.js $(node --version) found"
    
    # Create installation directory
    log_info "Creating installation directory..."
    mkdir -p "$INSTALL_DIR"
    mkdir -p "$BIN_DIR"
    
    # Copy files to installation directory
    log_info "Copying files..."
    rm -rf "$INSTALL_DIR/repo"
    cp -r "$SCRIPT_DIR" "$INSTALL_DIR/repo"
    
    # Install dependencies and build
    cd "$INSTALL_DIR/repo"
    log_info "Installing dependencies..."
    npm install
    
    log_info "Building GucciLang..."
    npm run build
    
    # Create wrapper script
    log_info "Creating gucci command..."
    cat > "$BIN_DIR/gucci" << 'WRAPPER'
#!/bin/bash
# GucciLang wrapper script
GUCCI_HOME="$HOME/.guccilang"
node "$GUCCI_HOME/repo/dist/cli.js" "$@"
WRAPPER
    
    chmod +x "$BIN_DIR/gucci"
    
    # Setup shell
    shell_config=$(setup_shell)
    
    # Verify installation
    export PATH="$BIN_DIR:$PATH"
    
    echo ""
    log_success "GucciLang installed successfully!"
    echo ""
    echo -e "${CYAN}Installation location:${NC} $INSTALL_DIR"
    echo -e "${CYAN}Binary location:${NC} $BIN_DIR/gucci"
    echo ""
    echo -e "${CYAN}To start using GucciLang:${NC}"
    echo ""
    if [ -n "$shell_config" ]; then
        echo -e "  1. Restart your terminal, or run: ${YELLOW}source $shell_config${NC}"
    else
        echo -e "  1. Restart your terminal"
    fi
    echo -e "  2. Or add to PATH manually: ${YELLOW}export PATH=\"\$HOME/.guccilang/bin:\$PATH\"${NC}"
    echo ""
    echo -e "${CYAN}Quick start:${NC}"
    echo -e "  ${GREEN}gucci --help${NC}        Show help"
    echo -e "  ${GREEN}gucci repl${NC}          Start interactive REPL"
    echo -e "  ${GREEN}gucci file.gucci${NC}    Run a GucciLang file"
    echo ""
    echo -e "${MAGENTA}Happy coding with GucciLang! 🔥${NC}"
}

main "$@"
