#!/bin/bash
# GucciLang Installer - Cross-platform installation script for Unix systems
# 
# One-liner installation:
#   curl -fsSL https://raw.githubusercontent.com/NotUnHackable/GucciLang/main/install.sh | bash
#
# Or with wget:
#   wget -qO- https://raw.githubusercontent.com/NotUnHackable/GucciLang/main/install.sh | bash
#
# Supports: Debian/Ubuntu, Fedora/RHEL, Arch Linux, macOS, and other Unix systems

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
MAGENTA='\033[0;35m'
CYAN='\033[0;36m'
NC='\033[0m' # No Color

# Installation directory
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
}

log_info() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

log_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

log_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Detect OS
detect_os() {
    OS=""
    DISTRO=""
    
    case "$(uname -s)" in
        Linux*)
            OS="linux"
            # Detect Linux distribution
            if [ -f /etc/os-release ]; then
                . /etc/os-release
                DISTRO="$ID"
            elif [ -f /etc/debian_version ]; then
                DISTRO="debian"
            elif [ -f /etc/fedora-release ]; then
                DISTRO="fedora"
            elif [ -f /etc/arch-release ]; then
                DISTRO="arch"
            else
                DISTRO="unknown"
            fi
            ;;
        Darwin*)
            OS="macos"
            DISTRO="macos"
            ;;
        CYGWIN*|MINGW*|MSYS*)
            OS="windows"
            DISTRO="windows"
            log_warning "Windows detected via Git Bash/MSYS. Consider using install.ps1 for native Windows."
            ;;
        *)
            log_error "Unsupported operating system: $(uname -s)"
            exit 1
            ;;
    esac
    
    log_info "Detected OS: $OS ($DISTRO)"
}

# Check if a command exists
command_exists() {
    command -v "$1" >/dev/null 2>&1
}

# Install Node.js based on distribution
install_nodejs() {
    log_info "Node.js not found. Installing..."
    
    case "$DISTRO" in
        ubuntu|debian|linuxmint|pop)
            log_info "Installing Node.js via NodeSource for Debian/Ubuntu..."
            sudo apt-get update
            sudo apt-get install -y ca-certificates curl gnupg
            sudo mkdir -p /etc/apt/keyrings
            curl -fsSL https://deb.nodesource.com/gpgkey/nodesource-repo.gpg.key | sudo gpg --dearmor -o /etc/apt/keyrings/nodesource.gpg
            NODE_MAJOR=20
            echo "deb [signed-by=/etc/apt/keyrings/nodesource.gpg] https://deb.nodesource.com/node_$NODE_MAJOR.x nodistro main" | sudo tee /etc/apt/sources.list.d/nodesource.list
            sudo apt-get update
            sudo apt-get install -y nodejs
            ;;
        fedora|rhel|centos|rocky|almalinux)
            log_info "Installing Node.js via dnf for Fedora/RHEL..."
            sudo dnf install -y nodejs npm
            ;;
        arch|manjaro|endeavouros)
            log_info "Installing Node.js via pacman for Arch Linux..."
            sudo pacman -Sy --noconfirm nodejs npm
            ;;
        opensuse*|suse*)
            log_info "Installing Node.js via zypper for openSUSE..."
            sudo zypper install -y nodejs npm
            ;;
        alpine)
            log_info "Installing Node.js via apk for Alpine..."
            sudo apk add --no-cache nodejs npm
            ;;
        macos)
            if command_exists brew; then
                log_info "Installing Node.js via Homebrew..."
                brew install node
            else
                log_info "Installing Homebrew first..."
                /bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"
                eval "$(/opt/homebrew/bin/brew shellenv 2>/dev/null || /usr/local/bin/brew shellenv)"
                brew install node
            fi
            ;;
        *)
            # Fallback: use nvm
            log_info "Unknown distribution. Installing Node.js via nvm..."
            curl -o- https://raw.githubusercontent.com/nvm-sh/nvm/v0.39.7/install.sh | bash
            export NVM_DIR="$HOME/.nvm"
            [ -s "$NVM_DIR/nvm.sh" ] && \. "$NVM_DIR/nvm.sh"
            nvm install 20
            nvm use 20
            ;;
    esac
    
    # Verify installation
    if command_exists node; then
        log_success "Node.js $(node --version) installed successfully"
    else
        log_error "Failed to install Node.js. Please install it manually."
        exit 1
    fi
}

# Install git if needed
install_git() {
    log_info "Git not found. Installing..."
    
    case "$DISTRO" in
        ubuntu|debian|linuxmint|pop)
            sudo apt-get update && sudo apt-get install -y git
            ;;
        fedora|rhel|centos|rocky|almalinux)
            sudo dnf install -y git
            ;;
        arch|manjaro|endeavouros)
            sudo pacman -Sy --noconfirm git
            ;;
        opensuse*|suse*)
            sudo zypper install -y git
            ;;
        alpine)
            sudo apk add --no-cache git
            ;;
        macos)
            # Git comes with Xcode command line tools
            xcode-select --install 2>/dev/null || true
            ;;
        *)
            log_error "Please install git manually"
            exit 1
            ;;
    esac
}

# Setup shell configuration
setup_shell() {
    local shell_config=""
    local shell_name=""
    
    # Detect shell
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
    
    # Add to shell config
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
    
    # Also add to .profile for login shells
    if [ -f "$HOME/.profile" ]; then
        if ! grep -q ".guccilang/bin" "$HOME/.profile" 2>/dev/null; then
            echo "" >> "$HOME/.profile"
            echo "# GucciLang" >> "$HOME/.profile"
            echo "$path_line" >> "$HOME/.profile"
        fi
    fi
    
    echo "$shell_config"
}

# Main installation
main() {
    print_banner
    
    # Detect OS and distribution
    detect_os
    
    # Check and install dependencies
    if ! command_exists git; then
        install_git
    fi
    
    if ! command_exists node; then
        install_nodejs
    else
        log_info "Node.js $(node --version) found"
    fi
    
    if ! command_exists npm; then
        log_error "npm not found. Please reinstall Node.js"
        exit 1
    fi
    
    # Create installation directory
    log_info "Creating installation directory..."
    mkdir -p "$INSTALL_DIR"
    mkdir -p "$BIN_DIR"
    
    # Clone or update repository
    if [ -d "$INSTALL_DIR/repo" ]; then
        log_info "Updating GucciLang..."
        cd "$INSTALL_DIR/repo"
        git pull origin main 2>/dev/null || git pull origin master 2>/dev/null || true
    else
        log_info "Downloading GucciLang..."
        git clone --depth 1 https://github.com/NotUnHackable/GucciLang.git "$INSTALL_DIR/repo"
    fi
    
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

# Run main function
main "$@"
