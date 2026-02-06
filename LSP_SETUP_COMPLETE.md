# ✅ LSP Setup Complete!

Your Rivet Language Server is ready to test in VS Code.

## What Was Created

### VS Code Extension (`vscode-rivet/`)

```
vscode-rivet/
├── package.json                    # Extension manifest
├── tsconfig.json                   # TypeScript config
├── language-configuration.json     # Bracket matching, etc.
├── src/
│   └── extension.ts                # Main extension code
├── syntaxes/
│   └── rivet.tmLanguage.json       # Syntax highlighting
├── test-workspace/
│   └── hello.rv                    # Test file
├── .vscode/
│   ├── launch.json                 # Debug configuration
│   ├── tasks.json                  # Build tasks
│   └── settings.json               # Workspace settings
└── out/
    └── extension.js                # Compiled extension
```

### Status

✅ Language server built (`target/release/rivet-lsp`)
✅ Extension dependencies installed
✅ TypeScript compiled
✅ Test file created
✅ Ready to test!

## How to Test (3 Steps)

### 1. Open Extension in VS Code

```bash
cd vscode-rivet
code .
```

### 2. Press F5

A new VS Code window opens (Extension Development Host)

### 3. Open Test File

In the new window:
- **File → Open Folder** → `vscode-rivet/test-workspace`
- Open `hello.rv`

## What You'll See

### ✅ Syntax Highlighting
Keywords, types, and comments are colored

### ✅ Error Diagnostics (red squiggles)
- Line 21: `unknown_function()` - "Undefined function"
- Line 26: `return true` - "Type mismatch: expected i32, got bool"

### ✅ Auto-completion
Type these and press `Ctrl+Space` (or `Cmd+Space` on Mac):
- `fn` → function template
- `struct` → struct template
- `wasm` → import/export blocks
- `let` → variable binding
- `if` → if expression
- `match` → match expression

### ✅ Hover Information
Hover over keywords to see tooltips

## Verify It's Working

**View → Output → Select "Rivet Language Server"**

Expected output:
```
[Info - 2:30:00 PM] Rivet language server initialized
[Info - 2:30:01 PM] didOpen: file:///.../hello.rv
[Info - 2:30:01 PM] Publishing diagnostics for hello.rv
```

## Quick Reference

### Keyboard Shortcuts

| Action | Windows/Linux | Mac |
|--------|---------------|-----|
| Auto-complete | `Ctrl+Space` | `Cmd+Space` |
| Go to definition | `F12` | `F12` |
| Show hover | Hover mouse | Hover mouse |
| Command palette | `Ctrl+Shift+P` | `Cmd+Shift+P` |
| Debug extension | `F5` | `F5` |
| Reload window | `Ctrl+R` | `Cmd+R` |

### View Panels

- **Output Panel**: `View → Output` → Select "Rivet Language Server"
- **Debug Console**: `View → Debug Console`
- **Problems Panel**: `View → Problems` (shows all diagnostics)

## Testing Features

### Test Error Diagnostics

Modify `hello.rv`:

```rivet
// Should show error
wasm export fn test() {
    nonexistent_function();
}

// Should show type error
wasm export fn bad() -> i32 {
    return true;
}
```

Save the file and watch red squiggles appear.

### Test Completions

1. Type `fn` in the file
2. Press `Ctrl+Space`
3. Select completion
4. Tab through snippet fields

### Test Real-Time Updates

1. Type an error (like `unknown()`)
2. Watch the red squiggle appear as you type
3. Hover over it to see the error message
4. Fix the error
5. Watch the squiggle disappear

## Troubleshooting

### No Diagnostics?

**Check server status:**
1. `View → Output`
2. Select "Rivet Language Server"
3. Look for "initialized" message

**If no output:**
- Check `target/release/rivet-lsp` exists
- Rebuild: `cargo build --release -p rivet-lsp`
- Reload window: `Ctrl+Shift+P` → "Reload Window"

### Extension Not Loading?

**Check Debug Console:**
1. `View → Debug Console`
2. Look for red errors

**Common fixes:**
```bash
# Recompile extension
cd vscode-rivet
npm run compile

# Rebuild language server
cd ..
cargo build --release -p rivet-lsp

# Try again - press F5
```

### Wrong Language Mode?

Check bottom-right corner of VS Code:
- Should say "Rivet"
- If it says "Plain Text", click and select "Rivet"

### Server Crashes?

**Enable verbose logging:**
1. In Extension Development Host
2. `File → Preferences → Settings`
3. Search "rivet trace"
4. Set to "verbose"
5. Reload window
6. Check Output panel for detailed logs

## Advanced: Enable Tracing

Create `.vscode/settings.json` in test-workspace:

```json
{
  "rivet.trace.server": "verbose"
}
```

Reload window to see detailed LSP messages.

## Next Steps

### 1. Test More Features

Try creating multiple files:
- `test1.rv` - Valid code
- `test2.rv` - Code with errors
- `test3.rv` - Complex examples

### 2. Test Performance

Create a large file (500+ lines) and test responsiveness.

### 3. Package Extension

```bash
# Install vsce
npm install -g @vscode/vsce

# Package
vsce package

# This creates vscode-rivet-0.1.0.vsix
```

### 4. Share Extension

Install the `.vsix` file:
1. `Extensions → ... menu → Install from VSIX`
2. Select `vscode-rivet-0.1.0.vsix`

## Documentation

- **QUICKSTART_LSP.md** - 5-minute quick start
- **TESTING_LSP.md** - Comprehensive testing guide
- **QUICK_TEST.md** - Step-by-step test instructions

## Success Checklist

- [x] Language server built
- [x] Extension dependencies installed
- [x] TypeScript compiled
- [x] Test file created
- [ ] Press F5 and test
- [ ] See syntax highlighting
- [ ] See error diagnostics
- [ ] Test auto-completion
- [ ] Verify server logs

## You're All Set!

Press F5 in the `vscode-rivet` folder and start testing! 🚀

---

**Questions?** Check TESTING_LSP.md for detailed troubleshooting.
