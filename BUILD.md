# Building Rivet

This guide covers building all components of the Rivet project.

## Prerequisites

### Required
- **Rust** 1.70+ (install via [rustup](https://rustup.rs/))
- **Cargo** (comes with Rust)

### For Node.js bindings
- **Node.js** 16+
- **npm** or **yarn**

## Quick Start

### 1. Build Everything

```bash
# Clone the repository
git clone https://github.com/rivet-lang/rivet.git
cd rivet

# Build all Rust crates
cargo build --release

# Build Node.js bindings (optional)
npm install
npm run build
```

### 2. Test

```bash
# Run all tests
cargo test

# Test the compiler
cargo run -p rivetc -- examples/add.rv

# Test the language server
cargo run -p rivet-lsp
```

## Building Individual Components

### Compiler (rivetc)

```bash
# Development build
cargo build -p rivetc

# Release build (optimized)
cargo build --release -p rivetc

# Install globally
cargo install --path rivetc

# Now use it
rivetc examples/add.rv -o add.wasm
```

### Language Server (rivet-lsp)

```bash
# Development build
cargo build -p rivet-lsp

# Release build
cargo build --release -p rivet-lsp

# Run directly
cargo run -p rivet-lsp

# Or use the binary
./target/release/rivet-lsp
```

### Node.js Bindings (rivet-napi)

#### First Time Setup

```bash
# Install dependencies
npm install
```

#### Build for Current Platform

```bash
# Development build
npm run build:debug

# Release build (optimized)
npm run build
```

This creates a `.node` file in the project root.

#### Build for All Platforms

```bash
# Generate artifacts for all supported platforms
npm run artifacts
```

This requires cross-compilation setup or GitHub Actions.

#### Build Universal Binary (macOS only)

```bash
npm run universal
```

Creates a universal binary supporting both x64 and ARM64.

## Platform-Specific Notes

### macOS

No special setup needed. Both architectures (Intel and Apple Silicon) are supported.

```bash
cargo build --release
npm run build
```

### Linux

For MUSL targets (Alpine, etc.):

```bash
# Install MUSL target
rustup target add x86_64-unknown-linux-musl

# Build for MUSL
cargo build --release --target x86_64-unknown-linux-musl
```

### Windows

Make sure you have the MSVC toolchain:

```bash
# Install MSVC target (if needed)
rustup target add x86_64-pc-windows-msvc

cargo build --release
npm run build
```

## Cross-Compilation

### Using cargo-cross

```bash
# Install cross
cargo install cross

# Build for Linux from macOS
cross build --release --target x86_64-unknown-linux-gnu

# Build for Windows from Linux
cross build --release --target x86_64-pc-windows-msvc
```

### NAPI-RS Cross-Compilation

NAPI-RS supports building for multiple platforms:

```bash
# Build for specific target
npm run build -- --target x86_64-apple-darwin

# Build for all targets defined in package.json
npm run artifacts
```

## Development Workflow

### Watch Mode

```bash
# Watch and rebuild on changes
cargo watch -x "build -p rivetc"

# Or with tests
cargo watch -x "test -p rivetc"
```

### Incremental Builds

Cargo uses incremental compilation by default in debug mode:

```bash
# Fast incremental builds
cargo build

# Clean rebuild
cargo clean && cargo build
```

### Optimized Debug Builds

For faster debug builds with some optimization:

```bash
# Add to Cargo.toml:
[profile.dev]
opt-level = 1

cargo build
```

## Build Profiles

### Debug (default)

```bash
cargo build
```

- Fast compilation
- No optimizations
- Debug symbols included
- Larger binary size

### Release

```bash
cargo build --release
```

- Slower compilation
- Full optimizations
- Smaller binary size
- ~10-100x faster runtime

### Custom Profile

Add to `Cargo.toml`:

```toml
[profile.fast]
inherits = "release"
lto = "thin"
```

Then build:

```bash
cargo build --profile fast
```

## Build Artifacts

After building, artifacts are located:

```
target/
├── debug/
│   ├── rivetc          # Compiler binary
│   └── rivet-lsp       # Language server binary
├── release/
│   ├── rivetc          # Optimized binaries
│   └── rivet-lsp
└── doc/                # Generated documentation
```

For NAPI:

```
rivet-napi.darwin-arm64.node    # Platform-specific native module
rivet-napi.linux-x64-gnu.node
rivet-napi.win32-x64-msvc.node
...
```

## Build Times

Typical build times (M1 MacBook Pro):

- **Clean build (debug)**: ~45 seconds
- **Clean build (release)**: ~2 minutes
- **Incremental (debug)**: ~5 seconds
- **Incremental (release)**: ~15 seconds
- **NAPI build**: ~30 seconds

To speed up builds:

```bash
# Use mold linker (Linux)
cargo install mold
export RUSTFLAGS="-C link-arg=-fuse-ld=mold"

# Use lld (all platforms)
export RUSTFLAGS="-C link-arg=-fuse-ld=lld"
```

## Troubleshooting

### "rustc version not supported"

Update Rust:

```bash
rustup update
```

Or downgrade NAPI dependencies to match your Rust version.

### "cannot find -lSystem" (macOS)

Install Xcode Command Line Tools:

```bash
xcode-select --install
```

### "linking with cc failed" (Linux)

Install build essentials:

```bash
# Debian/Ubuntu
sudo apt-get install build-essential

# Fedora
sudo dnf install gcc
```

### NAPI build fails

Ensure Node.js version matches:

```bash
node --version  # Should be 16+
npm --version   # Should be 8+
```

Clear and rebuild:

```bash
rm -rf node_modules
npm install
npm run build
```

## CI/CD

### GitHub Actions

Example workflow:

```yaml
name: Build

on: [push, pull_request]

jobs:
  build:
    runs-on: ${{ matrix.os }}
    strategy:
      matrix:
        os: [ubuntu-latest, macos-latest, windows-latest]

    steps:
      - uses: actions/checkout@v3

      - name: Setup Rust
        uses: actions-rs/toolchain@v1
        with:
          toolchain: stable

      - name: Build
        run: cargo build --release

      - name: Test
        run: cargo test

      - name: Setup Node.js
        uses: actions/setup-node@v3
        with:
          node-version: 18

      - name: Build NAPI
        run: |
          npm install
          npm run build
```

## Next Steps

After building:

1. **Try examples**: `cargo run -p rivetc -- examples/add.rv`
2. **Run tests**: `cargo test`
3. **Read documentation**: `cargo doc --open`
4. **Setup editor**: See [ARCHITECTURE.md](ARCHITECTURE.md)
