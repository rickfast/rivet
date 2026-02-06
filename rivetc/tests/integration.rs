use rivetc;

#[test]
fn test_simple_function() {
    let source = r#"
        wasm export fn identity(x: i32) -> i32 {
            return x;
        }
    "#;

    let result = rivetc::compile(source);
    assert!(result.is_ok(), "Compilation failed: {:?}", result.err());

    let wasm = result.unwrap();
    assert!(!wasm.is_empty(), "Generated WASM is empty");

    // Check WASM magic number
    assert_eq!(&wasm[0..4], b"\0asm", "Invalid WASM magic number");
}

#[test]
fn test_arithmetic() {
    let source = r#"
        wasm import "env" {
            fn print(x: i32);
        }

        wasm export fn test(a: i32, b: i32) {
            print(a + b);
            print(a - b);
            print(a * b);
        }
    "#;

    let result = rivetc::compile(source);
    assert!(result.is_ok(), "Compilation failed: {:?}", result.err());
}

#[test]
fn test_type_error() {
    let source = r#"
        wasm export fn bad() -> i32 {
            return true;
        }
    "#;

    let result = rivetc::compile(source);
    assert!(result.is_err(), "Should have failed type checking");
}

#[test]
fn test_undefined_function() {
    let source = r#"
        wasm export fn bad() {
            unknown_function();
        }
    "#;

    let result = rivetc::compile(source);
    assert!(result.is_err(), "Should have failed - undefined function");
}

#[test]
fn test_imports_and_exports() {
    let source = r#"
        wasm import "env" {
            fn log(x: i32);
            fn add(a: i32, b: i32) -> i32;
        }

        wasm export fn process(x: i32) -> i32 {
            log(x);
            return add(x, x);
        }
    "#;

    let result = rivetc::compile(source);
    assert!(result.is_ok(), "Compilation failed: {:?}", result.err());
}
