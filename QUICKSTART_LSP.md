# Quick Start: Test Rivet LSP in VS Code

## 5-Minute Setup

### 1. Build the Language Server

```bash
cd /Users/rfast/git/rivet
cargo build --release -p rivet-lsp
```

### 2. Set Up VS Code Extension

```bash
cd vscode-rivet
npm install
npm run compile
```

### 3. Open in VS Code

```bash
code .
```

### 4. Press F5

This launches the Extension Development Host.

### 5. Create Test File

In the new VS Code window:
- Create file: `test.rv`
- Paste this code:

```rivet
wasm import "env" {
    fn print_i32(x: i32);
}

wasm export fn add(a: i32, b: i32) {
    print_i32(a + b);
}

// This should show an error
wasm export fn bad() {
    unknown_function();
}
```

## What to Expect

✅ **Syntax Highlighting** - Keywords, types, comments colored
✅ **Red Squiggles** - Under `unknown_function()` (undefined)
✅ **Auto-completion** - Type `fn` then `Ctrl+Space`
✅ **Hover Info** - Hover over keywords

## Verify It's Working

1. **View → Output**
2. Select "Rivet Language Server" from dropdown
3. Should see: "Rivet language server initialized"

## Test Completions

Type these and press `Ctrl+Space`:
- `fn` → function template
- `struct` → struct template
- `wasm` → import/export blocks
- `if` → if expression

## Troubleshooting

**No diagnostics?**
```bash
# Rebuild the server
cargo build --release -p rivet-lsp

# Check it exists
ls -lh target/release/rivet-lsp
```

**Extension not loading?**
```bash
# In vscode-rivet folder
npm run compile

# Check for errors in Debug Console
# View → Debug Console
```

**Wrong language mode?**
- Check bottom-right of VS Code
- Should say "Rivet"
- If not, click it and select "Rivet"

## Next Steps

See **TESTING_LSP.md** for comprehensive testing guide.
