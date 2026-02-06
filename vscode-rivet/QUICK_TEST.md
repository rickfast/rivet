# Quick Test Instructions

## 1. Build Language Server (if not already done)

```bash
cd /Users/rfast/git/rivet
cargo build --release -p rivet-lsp
```

## 2. Open Extension in VS Code

```bash
cd vscode-rivet
code .
```

## 3. Press F5

This opens Extension Development Host with Rivet support.

## 4. Open Test File

In the new window:
- **File → Open Folder**
- Select: `vscode-rivet/test-workspace`
- Open: `hello.rv`

## 5. What You Should See

✅ **Syntax Highlighting**
- Keywords (wasm, fn, export) are colored
- Types (i32) are highlighted
- Comments are distinct

✅ **Error Diagnostics** (red squiggles under):
- Line 21: `unknown_function()` → "Undefined function"
- Line 26: `return true` → "Type mismatch"

✅ **Auto-completion**
- Type `fn` → press `Ctrl+Space` → see function template
- Type `wasm` → press `Ctrl+Space` → see import/export options

✅ **Hover Information**
- Hover over keywords → see documentation

## 6. Check Server Status

**View → Output → Select "Rivet Language Server"**

You should see:
```
[Info] Rivet language server initialized
[Info] didOpen: file:///.../hello.rv
```

## Troubleshooting

If no diagnostics show:
1. Save the file (`Cmd+S` or `Ctrl+S`)
2. Check Output panel for errors
3. Reload window (`Cmd+Shift+P` → "Reload Window")

If extension doesn't load:
1. Check Debug Console (`View → Debug Console`)
2. Look for errors in red
3. Make sure you ran `npm install` and `npm run compile`

## Success!

When you see error squiggles and completion works, your LSP is running! 🎉
