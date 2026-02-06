# Rivet
### A deliberate, GC-backed systems language for WebAssembly

---

## 1. Overview

**Rivet** is a Rust-inspired programming language that compiles **exclusively to WebAssembly**, embraces the **WASM GC**, and makes responsibility for failure, mutation, allocation, and boundaries **explicit**.

Rivet intentionally removes Rust’s memory-safety model (lifetimes, borrow checker) and replaces it with:
- garbage-collected references,
- explicit nullability,
- explicit traps,
- and visible ABI boundaries.

Rivet is designed for:
- WASM component ecosystems
- host ↔ guest boundaries
- long-lived services and agents
- tooling, gateways, and runtime glue
- developers who value *clarity over cleverness*

---

## 2. Design Principles

### 2.1 Explicit Culpability
If something can:
- be absent,
- fail,
- trap,
- or mutate shared state,

…the code must say so.

There are **no implicit nulls**, no hidden panics, and no silent boundary conversions.

---

### 2.2 WASM Is the Platform
Rivet targets **WebAssembly only**.

It embraces:
- WASM GC reference types
- traps as a first-class failure mode
- explicit imports/exports
- ABI discipline at the boundary

There is no native backend, no JVM backend, and no C ABI.

---

### 2.3 Familiar, Not Safe-by-Default
Rivet borrows Rust’s:
- syntax,
- expressions,
- enums and pattern matching,
- traits and modules,

…but **does not** attempt to enforce memory safety through static analysis.

Instead, Rivet favors:
- readability,
- runtime clarity,
- optional debug contracts.

---

### 2.4 Boundaries Matter
All external interactions are explicit:
- WASM imports
- WASM exports
- traps
- ABI-safe types

The boundary is visible in syntax and enforced by grammar.

---

### 2.5 Pragmatic over Purist
Rivet:
- prefers runtime traps over complex type gymnastics,
- allows ergonomic defaults with explicit opt-outs,
- favors tooling friendliness and fast iteration.

---

## 3. Core Concepts

### 3.1 Values vs References

| Kind | Meaning |
|----|----|
| `T` | Value type |
| `ref T` | Non-null GC reference |
| `weak T` | Weak GC reference |
| `opt T` | Explicit optional |
| `ref T?` | Sugar for `opt ref T` |

There is **no implicit null**.

---

### 3.2 Allocation

GC allocation is explicit using the `@{}` literal.

```rivet
struct Point { x: i32, y: i32 }

let p: Point = Point { x: 1, y: 2 };     // value
let hp: ref Point = @{ x: 1, y: 2 };     // GC allocation
Allocation creates:

identity,

shared mutability,

GC-managed lifetime.

3.3 Explicit Nullability (opt)
All absence is represented by opt T.

let x: opt i32 = none;
let y: opt i32 = some(42);
Pattern matching:

match x {
  some(n) => n + 1,
  none => 0,
}
Unwrap & Trap
let n = x!; // traps if none
This is a deliberate act.

3.4 Traps vs Results
Situation	Mechanism
Programmer error	trap
Expected failure	opt / Result
Examples:

xs[i]        // traps if out of bounds
xs.get(i)   // returns opt T
x!          // traps if none
Traps compile directly to WASM traps.

4. Types
4.1 Primitive Types
bool

i8 i16 i32 i64 isize

u8 u16 u32 u64 usize

f32 f64

char

()

4.2 Strings
Str — immutable, UTF-8, GC-backed

let s: Str = "hello";
4.3 Structs
struct Counter {
  mut value: i32
}
Field mutability is explicit.

4.4 Enums
enum Expr {
  Int(i32),
  Add(ref Expr, ref Expr),
}
4.5 Traits
trait Render {
  fn draw(self: ref Self, canvas: ref Canvas);
}
Method receivers default to ref Self unless specified.

5. Collections
5.1 Vec
let xs: Vec<i32> = [1, 2, 3];
let ys = [0, ..xs, 4];
let zs = xs ++ ys;
Indexing:

xs[i]     // trap
xs[?i]   // opt T
xs.get(i)
5.2 Map
let m: Map<Str, i32> = {
  "Ada" => 37,
  "Grace" => 85
};

let m2 = { ..m, "Linus" => 55 };
5.3 Set
let tags: Set<Str> = set{ "wasm", "gc", "lang" };
5.4 Comprehensions
let evens = [for n in xs if n % 2 == 0 => n];
let pairs = [for a in xs for b in ys => (a, b)];
6. Control Flow
6.1 Conditionals
if x > 0 {
  foo();
} else {
  bar();
}
6.2 Loops
for x in xs {
  print(x);
}

while cond {
  step();
}
6.3 Match
match expr {
  some(x) => x,
  none => 0,
}
7. Functions
7.1 Declarations
fn add(a: i32, b: i32) -> i32 {
  a + b
}
Parameters may be patterns except at ABI boundaries.

7.2 Anonymous Functions
let f = fn(x: i32) -> i32 {
  x * 2
};
8. WASM Boundary
8.1 Import Blocks
wasm import "env" {
  fn log(s: Str) as "console_log";
  fn now_ms() -> f64;
}
Rules:

Signatures only

ABI-safe params only (ident: ty)

Optional rename with as

8.2 Exports
wasm export fn tick(dt: f32) {
  log("tick");
}
Rules:

Must have body

ABI-safe params only

No patterns

No self

8.3 ABI Parameter Restrictions
Allowed:

fn foo(x: i32, y: Str)
Disallowed:

fn foo((a, b): (i32, i32))
fn foo(self)
9. Equality & Identity
Operator	Meaning
==	Value equality (or identity if not comparable)
!=	Negation
is	Identity comparison
a is b    // same GC object
10. Error Handling
10.1 Result
fn parse(s: Str) -> Result<i32, ParseErr> {
  let n = s.to_i32()?;
  Ok(n)
}
? propagates errors.

10.2 Trapping APIs
panic("fatal");
assert(x > 0);
11. Modules & Namespaces
mod net;
use net::fetch;
12. Runtime Model (WASM GC)
ref T → WASM structref

opt ref T → nullable structref

Vec, Map, Set → GC objects

Traps → WASM traps

No manual memory management

13. Tooling
Suggested tooling names:

rivetc — compiler

rivet-lsp — language server, frontend written in typescript, using NAPI-RS

rivets — package manager

forge — build tool

anvil — optimizer

14. What Rivet Is Not
Not memory-safe by default

Not multi-backend

Not C-ABI compatible

Not a Rust replacement

15. Summary
Rivet is a language for developers who want:

Rust-like expressiveness

WASM-native execution

GC simplicity

explicit responsibility

Every allocation, absence, failure, and boundary is a rivet you intentionally drive.

🔩 Rivet makes the structure visible.
