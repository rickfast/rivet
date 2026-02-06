# @rivet-lang/language-server

Language server and compiler bindings for the Rivet programming language.

## Installation

```bash
npm install @rivet-lang/language-server
```

## Usage

### Compiler

```javascript
const { RivetCompiler } = require('@rivet-lang/language-server');

const compiler = new RivetCompiler();

// Compile Rivet source to WASM
const source = `
wasm export fn add(a: i32, b: i32) -> i32 {
    return a + b;
}
`;

const wasmBuffer = compiler.compile(source);
console.log('Compiled WASM:', wasmBuffer);

// Check for errors
const diagnostics = compiler.check(source);
if (diagnostics.length > 0) {
    console.error('Compilation errors:', diagnostics);
}
```

### Language Server

```javascript
const { LanguageServer } = require('@rivet-lang/language-server');

const server = new LanguageServer();

// Start the language server on stdio (for editor integration)
await server.start();

// Or check a document programmatically
const diagnostics = await server.checkDocument(source);
```

## API

### RivetCompiler

#### `compile(source: string): Buffer`

Compiles Rivet source code to WebAssembly binary format.

**Parameters:**
- `source`: Rivet source code as a string

**Returns:** Buffer containing the compiled WASM binary

**Throws:** Error if compilation fails

#### `check(source: string): Diagnostic[]`

Type-checks Rivet source code and returns diagnostics.

**Parameters:**
- `source`: Rivet source code as a string

**Returns:** Array of diagnostic objects

### LanguageServer

#### `start(): Promise<void>`

Starts the language server on stdio for editor integration.

#### `checkDocument(source: string): Promise<Diagnostic[]>`

Checks a document and returns diagnostics.

**Parameters:**
- `source`: Rivet source code as a string

**Returns:** Promise resolving to array of diagnostics

### Diagnostic

```typescript
interface Diagnostic {
  line: number;
  column: number;
  message: string;
  severity: string;
}
```

## Editor Integration

The language server can be integrated with editors that support the Language Server Protocol (LSP).

### VS Code

Add to your `settings.json`:

```json
{
  "rivet.languageServer": {
    "command": "node",
    "args": [
      "/path/to/node_modules/@rivet-lang/language-server/index.js"
    ]
  }
}
```

### Neovim

Using `nvim-lspconfig`:

```lua
local lspconfig = require('lspconfig')
local configs = require('lspconfig.configs')

if not configs.rivet then
  configs.rivet = {
    default_config = {
      cmd = {'node', '/path/to/node_modules/@rivet-lang/language-server/index.js'},
      filetypes = {'rivet'},
      root_dir = lspconfig.util.root_pattern('Cargo.toml', '.git'),
    },
  }
end

lspconfig.rivet.setup{}
```

## Features

- ✅ Syntax highlighting
- ✅ Error diagnostics
- ✅ Auto-completion
- ✅ Hover information
- ✅ Go to definition
- ✅ Document symbols

## Platform Support

Pre-built binaries are available for:

- macOS (x64, ARM64)
- Linux (x64, ARM64, both glibc and musl)
- Windows (x64, ARM64)

## License

MIT OR Apache-2.0
