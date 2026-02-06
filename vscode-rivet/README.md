# Rivet VS Code Extension

Language support for the Rivet programming language.

## Features

- **Syntax Highlighting** - Full syntax highlighting for Rivet code
- **Error Diagnostics** - Real-time error checking
- **Auto-completion** - Intelligent code completion
- **Hover Information** - Type information on hover
- **Go to Definition** - Jump to symbol definitions
- **Document Symbols** - Outline view for Rivet files

## Requirements

The Rivet language server must be built:

```bash
cd ..
cargo build --release -p rivet-lsp
```

## Development

### Setup

1. Install dependencies:
   ```bash
   npm install
   ```

2. Build the extension:
   ```bash
   npm run compile
   ```

### Testing

1. Open this folder in VS Code
2. Press F5 to launch Extension Development Host
3. Create a `.rv` file and start coding
4. The language server will automatically start

### Watch Mode

For continuous development:

```bash
npm run watch
```

This will automatically recompile TypeScript on changes.

## Extension Settings

This extension contributes the following settings:

* `rivet.trace.server`: Enable/disable tracing of communication with the language server

## Known Issues

- Local variables (let bindings) not yet implemented in compiler
- Comparison operators have type checking issues

## Release Notes

### 0.1.0

Initial release:
- Syntax highlighting
- Language server integration
- Basic diagnostics and completion
