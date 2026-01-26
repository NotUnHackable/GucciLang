# GucciLang Installation Guide

## One-Liner Installations

### Linux / macOS

```bash
# Using curl (recommended)
curl -fsSL https://raw.githubusercontent.com/NotUnHackable/GucciLang/main/install.sh | bash

# Using wget
wget -qO- https://raw.githubusercontent.com/NotUnHackable/GucciLang/main/install.sh | bash
```

### Windows

```powershell
# PowerShell (run as Administrator)
irm https://raw.githubusercontent.com/NotUnHackable/GucciLang/main/install.ps1 | iex
```

## Supported Systems

### Linux Distributions

| Distribution | Package Manager | Auto-Install |
|--------------|----------------|--------------|
| Debian/Ubuntu/Mint | apt | ✅ Node.js via NodeSource |
| Fedora/RHEL/CentOS | dnf | ✅ Node.js from repositories |
| Arch/Manjaro | pacman | ✅ Node.js from repositories |
| openSUSE | zypper | ✅ Node.js from repositories |
| Alpine | apk | ✅ Node.js from repositories |
| Other | nvm fallback | ✅ Node.js via nvm |

### macOS

- **Homebrew** - Auto-installs if missing
- All macOS versions with bash/zsh

### Windows

- **Windows 10/11** with:
  - winget (Windows Package Manager) - Preferred
  - Chocolatey - Fallback
  - Scoop - Fallback
  - Manual download - Last resort

## Local Installation (From Source)

If you already have the source code:

```bash
# Navigate to GucciLang directory
cd GucciLang

# Run local installer
./install-local.sh
```

This will:
1. Check for Node.js (exits if not found)
2. Copy files to `~/.guccilang/repo`
3. Build the project
4. Create `gucci` command in `~/.guccilang/bin`
5. Add to your PATH automatically

## Post-Installation

### Verify Installation

```bash
# Check version
gucci --help

# Run example
gucci examples/hello.gucci

# Start REPL
gucci repl
```

### Add to PATH (if needed)

If `gucci` is not found after installation:

**Linux/macOS:**
```bash
echo 'export PATH="$HOME/.guccilang/bin:$PATH"' >> ~/.bashrc
source ~/.bashrc
```

**Windows (PowerShell):**
```powershell
$env:Path = "$env:USERPROFILE\.guccilang\bin;$env:Path"
```

## Manual Installation (npm)

```bash
# Clone repository
git clone https://github.com/NotUnHackable/GucciLang.git
cd GucciLang

# Install dependencies
npm install

# Build project
npm run build

# Run directly
node dist/cli.js examples/hello.gucci
```

## Uninstall

### Linux/macOS

```bash
# Remove installation
rm -rf ~/.guccilang

# Remove from PATH (edit your shell config)
# Remove the line containing ".guccilang/bin" from:
# - ~/.bashrc (Bash)
# - ~/.zshrc (Zsh)
# - ~/.config/fish/config.fish (Fish)
```

### Windows

```powershell
# Remove installation
Remove-Item -Recurse -Force "$env:USERPROFILE\.guccilang"

# Remove from PATH
# Go to: System Properties → Environment Variables
# Edit "Path" and remove the .guccilang\bin entry
```

## Troubleshooting

### Node.js not found after auto-install

Restart your terminal or refresh PATH:

```bash
# Linux/macOS
source ~/.bashrc  # or ~/.zshrc

# Windows (PowerShell)
$env:Path = [Environment]::GetEnvironmentVariable("Path","User")
```

### Permission denied on Linux/macOS

```bash
chmod +x install.sh
./install.sh
```

### Git not found

**Debian/Ubuntu:**
```bash
sudo apt update && sudo apt install git
```

**Fedora/RHEL:**
```bash
sudo dnf install git
```

**Arch:**
```bash
sudo pacman -S git
```

**macOS:**
```bash
xcode-select --install
```

**Windows:**
```powershell
winget install Git.Git
```

### npm ERR! during installation

```bash
# Clear npm cache
npm cache clean --force

# Try again
cd ~/.guccilang/repo
npm install
npm run build
```

## Requirements

- **Node.js**: v16 or higher (auto-installed by scripts)
- **npm**: Comes with Node.js
- **Git**: For cloning repository (auto-installed by scripts)

## What Gets Installed

```
~/.guccilang/
├── repo/              # GucciLang source code
│   ├── dist/          # Compiled JavaScript
│   ├── src/           # TypeScript source
│   ├── examples/      # Example programs
│   └── node_modules/  # Dependencies
└── bin/
    └── gucci          # Command wrapper
```

## Next Steps

After installation, check out:
- [README.md](README.md) - Full documentation
- [examples/](examples/) - Example programs
- `gucci repl` - Interactive REPL

Happy coding! 🔥
