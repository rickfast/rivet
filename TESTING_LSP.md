# Testing the Rivet Language Server in VS Code

This guide walks you through testing the Rivet LSP in VS Code.

## Prerequisites

1. **VS Code** installed
2. **Node.js** 16+ installed
3. **Rivet language server** built

## Step 1: Build the Language Server

First, build the Rivet language server in release mode:

```bash
cd /Users/rfast/git/rivet
cargo build --release -p rivet-lsp
```

Verify it was built:

```bash
ls -lh target/release/rivet-lsp
```

You should see the binary (around 10-20 MB).

## Step 2: Set Up the VS Code Extension

Navigate to the extension directory and install dependencies:

```bash
cd vscode-rivet
npm install
```

## Step 3: Compile the Extension

Compile the TypeScript code:

```bash
npm run compile
```

This creates the `out/` directory with compiled JavaScript.

## Step 4: Open Extension in VS Code

Open the extension folder in VS Code:

```bash
code .
```

Or from VS Code: **File → Open Folder** → select `vscode-rivet`

## Step 5: Launch Extension Development Host

There are two ways:

### Method A: Press F5

1. Make sure you're in the `vscode-rivet` folder in VS Code
2. Press `F5` (or **Run → Start Debugging**)
3. A new VS Code window opens (Extension Development Host)

### Method B: Use Debug Menu

1. Click the Run/Debug icon in the sidebar (or `Ctrl+Shift+D`)
2. Select "Run Extension" from the dropdown
3. Click the green play button

## Step 6: Create a Test File

In the Extension Development Host window:

1. Create a new file: `test.rv`
2. VS Code should recognize it as Rivet (check bottom-right corner)

## Step 7: Test the Language Server

Try this code:

```rivet
// Test 1: Valid code - should have no errors
wasm import "env" {
    fn print_i32(x: i32);
}

wasm export fn test(a: i32, b: i32) {
    print_i32(a + b);
}

// Test 2: Error - undefined function
wasm export fn bad() {
    unknown_function();
}

// Test 3: Type error
wasm export fn wrong_type() -> i32 {
    return true;
}
```

## Step 8: Verify Features

### ✅ Syntax Highlighting

- Keywords should be colored (fn, wasm, export, etc.)
- Types should be highlighted (i32, bool)
- Comments should be distinct

### ✅ Error Diagnostics

You should see red squiggles under:
- Line with `unknown_function()` - "Undefined function"
- Line with `return true` - "Type mismatch"

### ✅ Auto-completion

1. Type `fn` and press `Ctrl+Space`
2. You should see completion suggestions
3. Select one to insert a snippet

Try typing these and pressing `Ctrl+Space`:
- `fn` → function snippet
- `struct` → struct snippet
- `wasm import` → import block
- `if` → if expression

### ✅ Hover Information

Hover your mouse over keywords or identifiers to see information.

### ✅ View Output

To see language server logs:

1. **View → Output**
2. Select "Rivet Language Server" from the dropdown
3. You'll see server startup and communication logs

## Step 9: Enable Tracing (Optional)

For detailed debugging:

1. **File → Preferences → Settings**
2. Search for "rivet trace"
3. Set to "verbose"
4. Reload window (**Ctrl+Shift+P** → "Reload Window")

Now check the Output panel for detailed LSP messages.

## Troubleshooting

### Language Server Not Starting

**Check the Output panel:**

1. View → Output
2. Select "Rivet Language Server"
3. Look for error messages

**Common issues:**

- **Binary not found**: Make sure you built with `cargo build --release -p rivet-lsp`
- **Permission denied**: Make the binary executable: `chmod +x target/release/rivet-lsp`
- **Path issues**: Check the path in `extension.ts` matches your build location

### No Syntax Highlighting

- Make sure the file extension is `.rv`
- Check the language mode (bottom-right corner of VS Code)
- If it says "Plain Text", click it and select "Rivet"

### No Diagnostics Showing

1. Make sure you have actual errors in the code
2. Save the file (`Ctrl+S`) to trigger checking
3. Check the Output panel for errors
4. Try closing and reopening the file

### Extension Not Loading

- Check for TypeScript compilation errors: `npm run compile`
- Look at the Debug Console (**View → Debug Console**)
- Try reloading the window: `Ctrl+Shift+P` → "Reload Window"

## Testing Different Features

### Test Diagnostics

```rivet
// Should show error: undefined function
wasm export fn test1() {
    foo();
}

// Should show error: type mismatch
wasm export fn test2() -> i32 {
    return true;
}

// Should show error: wrong number of arguments
wasm import "env" {
    fn print(x: i32);
}
wasm export fn test3() {
    print(1, 2);
}
```

### Test Completion

Type these and press `Ctrl+Space`:

```rivet
fn         // Should suggest function template
struct     // Should suggest struct template
let        // Should suggest let binding
if         // Should suggest if expression
match      // Should suggest match expression
wasm       // Should suggest wasm import/export
```

### Test Valid Code

```rivet
wasm import "env" {
    fn log(x: i32);
}

wasm export fn add(a: i32, b: i32) {
    log(a + b);
}

wasm export fn multiply(x: i32, y: i32) {
    log(x * y);
}
```

Should have no errors and full syntax highlighting.

## Viewing Server Logs

### Enable Trace Logging

Add to `.vscode/settings.json` in the Extension Development Host:

```json
{
  "rivet.trace.server": "verbose"
}
```

Then reload the window.

### Check Logs

**View → Output → Rivet Language Server**

You'll see messages like:

```
[Info - 2:30:00 PM] Rivet language server initialized
[Info - 2:30:01 PM] didOpen: file:///path/to/test.rv
[Info - 2:30:01 PM] Publishing diagnostics for test.rv
```

## Advanced Testing

### Test with Watch Mode

For active development:

1. In `vscode-rivet` terminal: `npm run watch`
2. Press F5 to start debugging
3. Edit `extension.ts`
4. Changes auto-compile
5. Reload extension host: `Ctrl+R` in Extension Development Host

### Test Multiple Files

1. Create a workspace folder
2. Add multiple `.rv` files
3. Test that all files get diagnostics

### Test Performance

1. Create a large `.rv` file (500+ lines)
2. Edit and observe responsiveness
3. Check memory usage in Task Manager

## Verifying Each LSP Feature

### ✅ textDocument/didOpen
- Open a `.rv` file
- Server should log "didOpen"
- Diagnostics should appear

### ✅ textDocument/didChange
- Type in the file
- Server should log "didChange"
- Diagnostics update in real-time

### ✅ textDocument/publishDiagnostics
- Introduce an error
- Red squiggles appear immediately
- Fix the error
- Squiggles disappear

### ✅ textDocument/completion
- Type partial keyword
- Press `Ctrl+Space`
- Completion list appears

### ✅ textDocument/hover
- Hover over keyword
- Tooltip appears with information

## Next Steps

Once everything works:

1. **Package the extension**: `vsce package`
2. **Publish to marketplace**: `vsce publish`
3. **Share with users**: Install via `.vsix` file

## Useful Commands

```bash
# Rebuild language server
cargo build --release -p rivet-lsp

# Compile extension
cd vscode-rivet && npm run compile

# Watch mode
npm run watch

# Clean and rebuild
rm -rf out node_modules
npm install
npm run compile
```

## Debugging Tips

### Debug the Language Server

Add logging to `rivet-lsp/src/backend.rs`:

```rust
self.client
    .log_message(MessageType::INFO, format!("Processing: {}", uri))
    .await;
```

### Debug the Extension

Add logging to `extension.ts`:

```typescript
console.log('Starting language client...');
```

View in **Help → Toggle Developer Tools → Console**

## Success Checklist

- [x] Extension loads in Development Host
- [x] `.rv` files are recognized
- [x] Syntax highlighting works
- [x] Error diagnostics appear
- [x] Completion suggestions work
- [x] Hover information shows
- [x] No errors in Output panel
- [x] Server starts successfully

If all checked, your LSP is working! 🎉
