# Rivet MVP Compiler

A minimal viable product compiler for the Rivet programming language that compiles to WebAssembly.

## Overview

Rivet is a Rust-inspired language that compiles exclusively to WebAssembly. This MVP implementation includes core language features like functions, arithmetic operations, WASM imports/exports, and basic type checking.

## Building

```bash
cargo build --release
```

## Usage

Compile a Rivet source file to WASM:

```bash
rivetc input.rv -o output.wasm
```

Emit WAT (text format) instead:

```bash
rivetc input.rv -o output.wat --emit-wat
```

## Supported Features (MVP)

- **Primitives**: i32, i64, f32, f64, bool
- **Functions**: Function declarations with parameters and return types
- **WASM Boundaries**: `wasm import` and `wasm export`
- **Arithmetic**: +, -, *, /, %
- **Function Calls**: Direct function calls with arguments
- **Type Checking**: Full type inference and validation

## Example

```rivet
wasm import "env" {
    fn print_i32(x: i32);
}

wasm export fn add(a: i32, b: i32) {
    print_i32(a + b);
}
```

Compile:
```bash
rivetc examples/add.rv -o add.wasm
```

## Known Limitations (MVP)

The MVP focuses on proving the core compilation pipeline works. The following are not yet implemented:

- **Let bindings**: Local variables (only function parameters work)
- **Comparisons**: Boolean comparison operators (==, <, >, etc.)
- **Control flow**: if/else, match expressions
- **Structs**: GC allocation and field access
- **opt T**: Optional types and pattern matching
- **Collections**: Vec, Map, Set
- **Loops**: for, while

These features are defined in the language spec (RIVET.md) and will be implemented in future iterations.

## Project Structure

```
rivet/
├── rivetc/              # Compiler crate
│   ├── src/
│   │   ├── main.rs      # CLI entry point
│   │   ├── lib.rs       # Public API
│   │   ├── ast.rs       # AST definitions
│   │   ├── error.rs     # Error types
│   │   ├── parser/      # Pest grammar & parser
│   │   ├── types/       # Type checker
│   │   └── codegen/     # WASM generation
│   └── tests/           # Integration tests
└── examples/            # Example Rivet programs
```

## Architecture

The compiler uses a three-phase pipeline:

1. **Parser**: Pest PEG parser generates AST from source
2. **Type Checker**: Validates types and builds symbol tables
3. **Codegen**: Generates WASM binary using wasm-encoder

## Testing

Run the test suite:

```bash
cargo test
```

Compile example programs:

```bash
for f in examples/*.rv; do rivetc "$f"; done
```

## License

MIT OR Apache-2.0
