# Rivet Architecture

## Overview

Rivet is a multi-crate Cargo workspace that provides:

1. **rivetc** - Core compiler (Rivet → WASM)
2. **rivet-lsp** - Language Server Protocol implementation
3. **rivet-napi** - Node.js bindings via NAPI-RS

## Crate Dependencies

```
rivet-napi
  ├── rivetc (compiler core)
  └── rivet-lsp (language server)
      └── rivetc (compiler core)
```

## Component Architecture

### 1. rivetc (Compiler)

**Location:** `rivetc/`

**Purpose:** Core compiler that transforms Rivet source code to WebAssembly binaries.

**Components:**
- **AST** (`ast.rs`) - Abstract Syntax Tree definitions
- **Parser** (`parser/`) - Pest PEG parser
  - `rivet.pest` - Grammar definition
  - `builder.rs` - AST construction
- **Type Checker** (`types/`) - Type inference and validation
  - `env.rs` - Symbol tables
  - `check.rs` - Type checking logic
- **Code Generator** (`codegen/`) - WASM emission
  - `module.rs` - Module generation
  - `types.rs` - Type mapping
  - `expr.rs` - Expression codegen

**Public API:**
```rust
pub fn compile(source: &str) -> Result<Vec<u8>>
```

**Binary:**
```bash
rivetc input.rv -o output.wasm
```

### 2. rivet-lsp (Language Server)

**Location:** `rivet-lsp/`

**Purpose:** Provides LSP features for editor integration.

**Components:**
- **Backend** (`backend.rs`) - LSP server implementation
  - Diagnostics (via compiler)
  - Hover information
  - Auto-completion
  - Document symbols
  - Semantic tokens
- **Diagnostics** (`diagnostics.rs`) - Error reporting

**Protocol:** Language Server Protocol (LSP) over stdio

**Features:**
- ✅ Real-time error diagnostics
- ✅ Keyword completion
- ✅ Hover hints
- ✅ Definition lookup
- ✅ Document symbols
- ✅ Semantic highlighting

**Usage:**
```bash
# Standalone binary
rivet-lsp

# Or via Node.js
node -e "require('@rivet-lang/language-server').LanguageServer.start()"
```

### 3. rivet-napi (Node.js Bindings)

**Location:** `rivet-napi/`

**Purpose:** Exposes Rust functionality to Node.js via NAPI-RS.

**Exposed Types:**

**RivetCompiler:**
```javascript
const compiler = new RivetCompiler();
const wasm = compiler.compile(source);      // Returns Buffer
const diags = compiler.check(source);       // Returns Diagnostic[]
```

**LanguageServer:**
```javascript
const server = new LanguageServer();
await server.start();                       // Start LSP on stdio
const diags = await server.checkDocument(source);
```

**Build Process:**
1. `napi-build` prepares Rust build
2. Compiles to platform-specific `.node` file
3. `index.js` loads correct binary for platform
4. TypeScript definitions in `index.d.ts`

**Supported Platforms:**
- macOS (x64, ARM64, universal)
- Linux (x64, ARM64, glibc and musl)
- Windows (x64, ARM64)

## Compilation Pipeline

```
┌─────────────┐
│ .rv source  │
└──────┬──────┘
       │
       ▼
┌─────────────────┐
│  Pest Parser    │ (rivet.pest)
│  pest_derive    │
└──────┬──────────┘
       │
       ▼
┌─────────────────┐
│  AST Builder    │ (parser/builder.rs)
│  Constructs AST │
└──────┬──────────┘
       │
       ▼
┌─────────────────┐
│  Type Checker   │ (types/check.rs)
│  Validates AST  │
│  Symbol tables  │
└──────┬──────────┘
       │
       ▼
┌─────────────────┐
│  Code Generator │ (codegen/module.rs)
│  wasm-encoder   │
└──────┬──────────┘
       │
       ▼
┌─────────────────┐
│  .wasm binary   │
└─────────────────┘
```

## Language Server Architecture

```
┌──────────────┐
│    Editor    │ (VS Code, Neovim, etc.)
└──────┬───────┘
       │ LSP (JSON-RPC over stdio)
       ▼
┌──────────────────┐
│  tower-lsp       │ LSP framework
└──────┬───────────┘
       │
       ▼
┌──────────────────┐
│ RivetLanguageServer │ (backend.rs)
│                    │
│ • did_open         │
│ • did_change       │
│ • hover            │
│ • completion       │
└──────┬─────────────┘
       │
       ▼
┌──────────────────┐
│  Diagnostics     │ (diagnostics.rs)
└──────┬───────────┘
       │
       ▼
┌──────────────────┐
│  rivetc::compile │ Compiler
└──────────────────┘
```

## Node.js Integration

```
┌──────────────────┐
│  JavaScript App  │
└──────┬───────────┘
       │
       ▼
┌──────────────────┐
│   index.js       │ Platform detection
└──────┬───────────┘
       │
       ▼
┌──────────────────┐
│ rivet-napi.node  │ Native module (per platform)
└──────┬───────────┘
       │
       ▼
┌──────────────────┐
│  NAPI-RS         │ Rust ↔ Node.js bridge
└──────┬───────────┘
       │
       ▼
┌──────────────────┐
│  rivet-napi      │ Rust bindings
│  • RivetCompiler │
│  • LanguageServer│
└──────┬───────────┘
       │
       ├─→ rivetc (compiler)
       └─→ rivet-lsp (language server)
```

## Data Flow Examples

### Compiling via CLI

```
User: rivetc input.rv -o output.wasm
  ↓
main.rs (CLI parsing)
  ↓
lib.rs::compile(source)
  ↓
parser::parse(source) → AST
  ↓
types::check(AST) → Typed AST
  ↓
codegen::generate(Typed AST) → Vec<u8>
  ↓
Write to output.wasm
```

### Editor Integration

```
User types in VS Code
  ↓
VS Code sends didChange (LSP)
  ↓
rivet-lsp receives via stdio
  ↓
backend.rs::did_change()
  ↓
diagnostics::check_document()
  ↓
rivetc::compile()
  ↓
Parse error? Type error?
  ↓
Return Diagnostic[]
  ↓
LSP response → VS Code
  ↓
Red squiggles appear
```

### Node.js Compilation

```
const { RivetCompiler } = require('@rivet-lang/language-server')
  ↓
index.js loads platform-specific .node file
  ↓
const compiler = new RivetCompiler()
  ↓
compiler.compile(source)
  ↓
NAPI-RS calls rivet-napi::RivetCompiler::compile
  ↓
rivetc::compile(source)
  ↓
Returns Vec<u8>
  ↓
NAPI-RS converts to Node.js Buffer
  ↓
Returns to JavaScript
```

## Key Design Decisions

1. **Multi-crate workspace** - Separation of concerns, reusable components
2. **Shared workspace dependencies** - Version consistency
3. **LSP uses compiler directly** - No duplication of logic
4. **NAPI-RS for Node.js** - Native performance, platform binaries
5. **Pest for parsing** - Declarative PEG grammar
6. **wasm-encoder** - Type-safe WASM generation
7. **tower-lsp** - Battle-tested LSP framework

## Performance Characteristics

- **Parser:** O(n) single-pass PEG parsing
- **Type Checker:** O(n) with symbol table lookups
- **Code Generator:** O(n) AST traversal
- **Overall:** Linear in source size

**Memory:**
- AST size ≈ 50-100 bytes per node
- Symbol tables: O(functions + variables)
- WASM output: ~2-5x source size

## Testing Strategy

### Unit Tests
- `rivetc/tests/` - Integration tests for compiler
- Each crate has module-level tests

### Integration Tests
- End-to-end compilation tests
- LSP protocol tests
- NAPI binding tests

### Example Programs
- `examples/*.rv` - Real-world examples
- Used for regression testing

## Build & Release

### Development Build
```bash
cargo build
```

### Release Build
```bash
cargo build --release
```

### NPM Package
```bash
npm run build              # Build for current platform
npm run build:debug        # Debug build
npm run universal          # Universal macOS binary
npm run artifacts          # All platforms
```

### Publishing
```bash
# Rust crates
cargo publish -p rivetc
cargo publish -p rivet-lsp

# NPM package
npm run prepublishOnly
npm publish
```

## Future Architecture

### Planned Additions
1. **rivet-fmt** - Code formatter
2. **rivet-test** - Test runner
3. **rivet-doc** - Documentation generator
4. **rivet-package** - Package manager
5. **rivet-repl** - Interactive REPL

### Potential Improvements
1. Incremental compilation
2. Query-based compilation (salsa)
3. Parallel type checking
4. Caching layer for LSP
5. WebAssembly Component Model support
