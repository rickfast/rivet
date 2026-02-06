# Rivet Programming Language

A Rust-inspired programming language that compiles exclusively to WebAssembly.

## Project Structure

This is a multi-crate Cargo workspace:

```
rivet/
├── rivetc/              # Core compiler
│   ├── src/
│   │   ├── ast.rs       # AST definitions
│   │   ├── parser/      # Pest parser
│   │   ├── types/       # Type checker
│   │   └── codegen/     # WASM code generator
│   └── tests/           # Compiler tests
│
├── rivet-lsp/           # Language server (LSP)
│   └── src/
│       ├── backend.rs   # LSP backend
│       └── diagnostics.rs
│
├── rivet-napi/          # Node.js bindings (NAPI-RS)
│   └── src/
│       └── lib.rs       # NAPI exports
│
├── examples/            # Example Rivet programs
├── package.json         # NPM package configuration
└── index.js             # NPM package entry point
```

## Building

### Compiler Only

```bash
cargo build --release -p rivetc
```

### Language Server

```bash
cargo build --release -p rivet-lsp
```

### NPM Package (with NAPI bindings)

```bash
npm install
npm run build
```

This will:
1. Compile the Rust code with NAPI-RS bindings
2. Generate platform-specific native modules
3. Create TypeScript definitions

## Usage

### Compiler CLI

```bash
# Compile a Rivet file
cargo run -p rivetc -- examples/add.rv -o output.wasm

# Or use the installed binary
rivetc examples/add.rv -o output.wasm
```

### Language Server

```bash
# Start the language server on stdio
cargo run -p rivet-lsp

# Or use the Node.js version
node -e "require('./index').LanguageServer.start()"
```

### NPM Package

```javascript
const { RivetCompiler, LanguageServer } = require('@rivet-lang/language-server');

// Compile Rivet to WASM
const compiler = new RivetCompiler();
const wasm = compiler.compile('wasm export fn add(a: i32, b: i32) -> i32 { return a + b; }');

// Start language server
const server = new LanguageServer();
await server.start();
```

## Development

### Running Tests

```bash
# Run all tests in workspace
cargo test

# Run specific crate tests
cargo test -p rivetc
cargo test -p rivet-lsp
```

### Building for Different Platforms

```bash
# Build for current platform
npm run build

# Build universal binary for macOS
npm run universal

# Generate artifacts for all platforms
npm run artifacts
```

## Workspace Dependencies

Shared dependencies are defined in the workspace `Cargo.toml`:

- `anyhow` - Error handling
- `serde` / `serde_json` - Serialization
- `tokio` - Async runtime

Each crate can use these with `dependency.workspace = true`.

## Publishing

### Cargo Crates

```bash
cargo publish -p rivetc
cargo publish -p rivet-lsp
```

### NPM Package

```bash
npm run prepublishOnly
npm publish
```

The NAPI-RS CLI will handle:
- Building for all target platforms
- Creating platform-specific packages
- Generating universal binaries for macOS

## Editor Integration

The language server can be used with any editor supporting LSP:

- **VS Code**: Use the language server through the NPM package
- **Neovim**: Configure with `nvim-lspconfig`
- **Emacs**: Use `lsp-mode` or `eglot`
- **Sublime**: Use LSP plugin

See [NPM_README.md](NPM_README.md) for integration examples.

## License

MIT OR Apache-2.0
