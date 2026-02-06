# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Rivet is a Rust-inspired programming language that compiles **exclusively to WebAssembly**. It embraces WASM GC and makes responsibility for failure, mutation, allocation, and boundaries explicit.

**Key differentiators from Rust:**
- No lifetimes or borrow checker
- Garbage-collected references instead of ownership
- Explicit nullability via `opt T`
- Traps as first-class failure mechanism
- WASM-only target (no native backend)

## Core Language Design Principles

### 1. Explicit Culpability
All potentially absent, failing, trapping, or mutating operations must be explicit in syntax:
- No implicit nulls (use `opt T` instead)
- No hidden panics
- No silent boundary conversions

### 2. Type System Fundamentals
- `T` — value type
- `ref T` — non-null GC reference
- `weak T` — weak GC reference
- `opt T` — explicit optional
- `ref T?` — sugar for `opt ref T`

**Allocation is explicit** via `@{}` literal:
```rivet
let p: Point = Point { x: 1, y: 2 };    // stack value
let hp: ref Point = @{ x: 1, y: 2 };    // GC allocation
```

### 3. WASM Boundary Rules
All WASM imports/exports have strict ABI constraints:

**Import blocks:**
- Signatures only (no implementations)
- ABI-safe parameters only (`ident: ty` — no patterns, tuples, or destructuring)
- Optional rename with `as`

**Export functions:**
- Must have body
- ABI-safe parameters only (no patterns, no `self`)
- Function must be at module level

**Invalid at boundaries:**
```rivet
// ❌ WRONG - pattern parameters not allowed at ABI boundary
wasm export fn process((x, y): (i32, i32)) { }

// ✅ CORRECT - simple identifiers only
wasm export fn process(x: i32, y: i32) { }
```

### 4. Error Handling Philosophy
- **Traps** (`panic`, `assert`, `!` operator) — for programmer errors and unrecoverable failures
- **`opt T`** — for expected absence
- **`Result<T, E>`** — for expected, recoverable errors

```rivet
xs[i]        // traps if out of bounds
xs[?i]       // returns opt T
x!           // traps if x is none
parse(s)?    // propagates Result error
```

## Implementation Architecture

### Compiler Phases
The compiler (tentatively named `rivetc`) should follow these phases:

1. **Lexing/Parsing** → AST
2. **Type checking** → Typed AST
3. **WASM GC codegen** → `.wasm` binary

### Key Compilation Targets
- `ref T` → WASM `structref`
- `opt ref T` → nullable `structref`
- Collections (`Vec`, `Map`, `Set`) → GC objects
- Traps → WASM `unreachable` instruction
- `match` → WASM `br_table` where applicable

### Runtime Model
- **No manual memory management** — all allocations are GC-managed
- **Value types** are stack-allocated or inlined
- **Reference types** go through WASM GC proposal
- **Strings** (`Str`) are immutable, UTF-8, GC-backed

## Syntax Patterns to Watch For

### Comprehensions
```rivet
[for x in xs if pred(x) => transform(x)]
[for a in as for b in bs => (a, b)]
```

### Spread Operators
```rivet
let ys = [0, ..xs, 4];          // Vec spread
let m2 = { ..m, "key" => val }; // Map spread
```

### Index Operators
- `xs[i]` — panicking index
- `xs[?i]` — optional index (returns `opt T`)
- `xs.get(i)` — method call (also returns `opt T`)

### Pattern Matching
All `match` expressions must be exhaustive. The compiler should enforce:
- All enum variants covered
- `opt T` requires both `some(x)` and `none` arms
- Boolean expressions require both `true` and `false` (or `_`)

## Development Priorities

When implementing Rivet:

1. **Start with minimal viable type system:**
   - Primitives (`i32`, `bool`, etc.)
   - Structs with explicit field mutability
   - `opt T` and pattern matching
   - Basic functions (no traits yet)

2. **Build WASM boundary support early:**
   - Import/export parsing
   - ABI parameter validation
   - Ensure patterns are rejected at boundaries

3. **Implement GC allocation (`@{}`) before collections:**
   - Collections depend on GC semantics
   - Need reference identity for `is` operator

4. **Add traits after core language works:**
   - Traits require more complex codegen
   - Method dispatch needs resolution

## Testing Strategy

When writing tests:
- Test ABI boundary restrictions exhaustively (they're a common error source)
- Verify trap behavior (don't just test happy paths)
- Test nullability edge cases (`none` handling)
- Validate that value vs reference semantics work correctly
- Test pattern match exhaustiveness checking

## Common Gotchas

1. **Mutation is per-field, not per-binding:**
   ```rivet
   struct Counter { mut value: i32 }
   let c = Counter { value: 0 };  // c is immutable but c.value is mutable
   c.value = 42;  // ✅ allowed
   ```

2. **Equality vs Identity:**
   - `==` for value equality (or identity if not value-comparable)
   - `is` for GC identity comparison

3. **Indexing has two forms:**
   - `xs[i]` traps on out-of-bounds
   - `xs[?i]` returns `opt T`

4. **Function receivers default to `ref Self`:**
   ```rivet
   trait Render {
     fn draw(self: ref Self, canvas: ref Canvas);  // explicit
     fn update(canvas: ref Canvas);                 // implicit ref Self
   }
   ```
