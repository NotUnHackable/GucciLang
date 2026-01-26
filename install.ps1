# GucciLang Installer for Windows
# 
# One-liner installation (run in PowerShell as Administrator):
#   irm https://raw.githubusercontent.com/AaryanParpani/GucciLang/main/install.ps1 | iex
#
# Or download and run:
#   Invoke-WebRequest -Uri "https://raw.githubusercontent.com/AaryanParpani/GucciLang/main/install.ps1" -OutFile "install.ps1"
#   .\install.ps1

$ErrorActionPreference = "Stop"

# Configuration
$INSTALL_DIR = "$env:USERPROFILE\.guccilang"
$BIN_DIR = "$INSTALL_DIR\bin"
$REPO_DIR = "$INSTALL_DIR\repo"

function Write-Banner {
    Write-Host ""
    Write-Host "   ██████╗ ██╗   ██╗ ██████╗ ██████╗██╗██╗      █████╗ ███╗   ██╗ ██████╗ " -ForegroundColor Magenta
    Write-Host "  ██╔════╝ ██║   ██║██╔════╝██╔════╝██║██║     ██╔══██╗████╗  ██║██╔════╝ " -ForegroundColor Magenta
    Write-Host "  ██║  ███╗██║   ██║██║     ██║     ██║██║     ███████║██╔██╗ ██║██║  ███╗" -ForegroundColor Magenta
    Write-Host "  ██║   ██║██║   ██║██║     ██║     ██║██║     ██╔══██║██║╚██╗██║██║   ██║" -ForegroundColor Magenta
    Write-Host "  ╚██████╔╝╚██████╔╝╚██████╗╚██████╗██║███████╗██║  ██║██║ ╚████║╚██████╔╝" -ForegroundColor Magenta
    Write-Host "   ╚═════╝  ╚═════╝  ╚═════╝ ╚═════╝╚═╝╚══════╝╚═╝  ╚═╝╚═╝  ╚═══╝ ╚═════╝ " -ForegroundColor Magenta
    Write-Host ""
    Write-Host "Write less. Fuse everything. Run fast." -ForegroundColor Cyan
    Write-Host ""
}

function Write-Info {
    param([string]$Message)
    Write-Host "[INFO] " -ForegroundColor Blue -NoNewline
    Write-Host $Message
}

function Write-Success {
    param([string]$Message)
    Write-Host "[SUCCESS] " -ForegroundColor Green -NoNewline
    Write-Host $Message
}

function Write-Warning {
    param([string]$Message)
    Write-Host "[WARNING] " -ForegroundColor Yellow -NoNewline
    Write-Host $Message
}

function Write-Error {
    param([string]$Message)
    Write-Host "[ERROR] " -ForegroundColor Red -NoNewline
    Write-Host $Message
}

function Test-Command {
    param([string]$Command)
    $oldPreference = $ErrorActionPreference
    $ErrorActionPreference = 'SilentlyContinue'
    $result = Get-Command $Command -ErrorAction SilentlyContinue
    $ErrorActionPreference = $oldPreference
    return $null -ne $result
}

function Install-NodeJS {
    Write-Info "Node.js not found. Installing via winget..."
    
    # Check if winget is available
    if (Test-Command "winget") {
        try {
            winget install OpenJS.NodeJS.LTS --silent --accept-package-agreements --accept-source-agreements
            # Refresh PATH
            $env:Path = [System.Environment]::GetEnvironmentVariable("Path","Machine") + ";" + [System.Environment]::GetEnvironmentVariable("Path","User")
        }
        catch {
            Write-Warning "winget installation failed. Trying alternative method..."
            Install-NodeJS-Manual
        }
    }
    elseif (Test-Command "choco") {
        Write-Info "Installing Node.js via Chocolatey..."
        choco install nodejs-lts -y
        # Refresh PATH
        $env:Path = [System.Environment]::GetEnvironmentVariable("Path","Machine") + ";" + [System.Environment]::GetEnvironmentVariable("Path","User")
    }
    elseif (Test-Command "scoop") {
        Write-Info "Installing Node.js via Scoop..."
        scoop install nodejs-lts
    }
    else {
        Install-NodeJS-Manual
    }
    
    # Verify installation
    if (Test-Command "node") {
        $version = node --version
        Write-Success "Node.js $version installed successfully"
    }
    else {
        Write-Error "Failed to install Node.js. Please install it manually from https://nodejs.org/"
        exit 1
    }
}

function Install-NodeJS-Manual {
    Write-Info "Downloading Node.js installer..."
    
    $nodeVersion = "20.11.0"
    $arch = if ([Environment]::Is64BitOperatingSystem) { "x64" } else { "x86" }
    $installerUrl = "https://nodejs.org/dist/v$nodeVersion/node-v$nodeVersion-$arch.msi"
    $installerPath = "$env:TEMP\node-installer.msi"
    
    try {
        Invoke-WebRequest -Uri $installerUrl -OutFile $installerPath -UseBasicParsing
        Write-Info "Running Node.js installer..."
        Start-Process msiexec.exe -ArgumentList "/i", $installerPath, "/quiet", "/norestart" -Wait
        Remove-Item $installerPath -Force -ErrorAction SilentlyContinue
        
        # Refresh PATH
        $env:Path = [System.Environment]::GetEnvironmentVariable("Path","Machine") + ";" + [System.Environment]::GetEnvironmentVariable("Path","User")
    }
    catch {
        Write-Error "Failed to download/install Node.js. Please install manually from https://nodejs.org/"
        exit 1
    }
}

function Install-Git {
    Write-Info "Git not found. Installing..."
    
    if (Test-Command "winget") {
        winget install Git.Git --silent --accept-package-agreements --accept-source-agreements
    }
    elseif (Test-Command "choco") {
        choco install git -y
    }
    elseif (Test-Command "scoop") {
        scoop install git
    }
    else {
        Write-Error "Please install Git manually from https://git-scm.com/download/win"
        exit 1
    }
    
    # Refresh PATH
    $env:Path = [System.Environment]::GetEnvironmentVariable("Path","Machine") + ";" + [System.Environment]::GetEnvironmentVariable("Path","User")
}

function Add-ToPath {
    param([string]$PathToAdd)
    
    $currentPath = [Environment]::GetEnvironmentVariable("Path", "User")
    
    if ($currentPath -notlike "*$PathToAdd*") {
        $newPath = "$PathToAdd;$currentPath"
        [Environment]::SetEnvironmentVariable("Path", $newPath, "User")
        $env:Path = "$PathToAdd;$env:Path"
        Write-Success "Added $PathToAdd to PATH"
    }
}

function Main {
    Write-Banner
    
    Write-Info "Detected: Windows $([Environment]::OSVersion.Version)"
    
    # Check and install dependencies
    if (-not (Test-Command "git")) {
        Install-Git
    }
    
    if (-not (Test-Command "node")) {
        Install-NodeJS
    }
    else {
        $version = node --version
        Write-Info "Node.js $version found"
    }
    
    if (-not (Test-Command "npm")) {
        Write-Error "npm not found. Please reinstall Node.js"
        exit 1
    }
    
    # Create installation directory
    Write-Info "Creating installation directory..."
    New-Item -ItemType Directory -Path $INSTALL_DIR -Force | Out-Null
    New-Item -ItemType Directory -Path $BIN_DIR -Force | Out-Null
    
    # Clone or update repository
    if (Test-Path "$REPO_DIR\.git") {
        Write-Info "Updating GucciLang..."
        Push-Location $REPO_DIR
        git pull origin main 2>$null
        if ($LASTEXITCODE -ne 0) {
            git pull origin master 2>$null
        }
        Pop-Location
    }
    else {
        Write-Info "Downloading GucciLang..."
        if (Test-Path $REPO_DIR) {
            Remove-Item -Path $REPO_DIR -Recurse -Force
        }
        git clone --depth 1 https://github.com/AaryanParpani/GucciLang.git $REPO_DIR
    }
    
    # Install dependencies and build
    Push-Location $REPO_DIR
    
    Write-Info "Installing dependencies..."
    npm install
    
    Write-Info "Building GucciLang..."
    npm run build
    
    Pop-Location
    
    # Create batch wrapper script
    Write-Info "Creating gucci command..."
    $batchContent = @"
@echo off
node "%USERPROFILE%\.guccilang\repo\dist\cli.js" %*
"@
    Set-Content -Path "$BIN_DIR\gucci.cmd" -Value $batchContent
    
    # Create PowerShell wrapper
    $psContent = @"
#!/usr/bin/env pwsh
node "`$env:USERPROFILE\.guccilang\repo\dist\cli.js" @args
"@
    Set-Content -Path "$BIN_DIR\gucci.ps1" -Value $psContent
    
    # Add to PATH
    Add-ToPath $BIN_DIR
    
    Write-Host ""
    Write-Success "GucciLang installed successfully!"
    Write-Host ""
    Write-Host "To start using GucciLang:" -ForegroundColor Cyan
    Write-Host ""
    Write-Host "  1. Restart your terminal (or open a new one)"
    Write-Host "  2. Or refresh PATH: " -NoNewline
    Write-Host "`$env:Path = [Environment]::GetEnvironmentVariable('Path','User')" -ForegroundColor Yellow
    Write-Host ""
    Write-Host "Quick start:" -ForegroundColor Cyan
    Write-Host "  gucci --help" -ForegroundColor Green -NoNewline
    Write-Host "        Show help"
    Write-Host "  gucci repl" -ForegroundColor Green -NoNewline
    Write-Host "          Start interactive REPL"
    Write-Host "  gucci file.gucci" -ForegroundColor Green -NoNewline
    Write-Host "    Run a GucciLang file"
    Write-Host ""
    Write-Host "Happy coding with GucciLang! 🔥" -ForegroundColor Magenta
}

# Run main function
Main
