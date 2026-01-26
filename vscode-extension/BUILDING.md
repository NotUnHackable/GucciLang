# Building and Installing the Extension

## Prerequisites
- Node.js and npm (or bun)
- VS Code
- `vsce` (Visual Studio Code Extensions CLI)

## Installation

1. Install dependencies:
   ```bash
   bun install
   ```
   or
   ```bash
   npm install
   ```

2. Compile the extension:
   ```bash
   bun run compile
   ```
   or
   ```bash
   npm run compile
   ```

## Packaging

To create a `.vsix` file for installation:

```bash
bun package
```
or 
```bash
vsce package
```

This will create a `guccilang-1.0.0.vsix` file.

## Installing in VS Code

### Method 1: CLI
```bash
code --install-extension guccilang-1.0.0.vsix
```

### Method 2: VS Code UI
1. Open VS Code
2. Go to Extensions (`Ctrl+Shift+X`)
3. Click the `...` menu in the top right
4. Select "Install from VSIX..."
5. Choose the file generated in the previous step

## Development

To debug the extension:
1. Open the `vscode-extension` folder in VS Code
2. Press `F5` to start a new Extension Development Host window
3. Open a `.gucci` file to test the features
