pub mod ast;
pub mod error;
pub mod parser;
pub mod types;
pub mod codegen;

pub use error::Error;

pub type Result<T> = std::result::Result<T, Error>;

/// Compile a Rivet source file to WASM binary
pub fn compile(source: &str) -> Result<Vec<u8>> {
    // Parse source to AST
    let ast = parser::parse(source)?;

    // Type check
    let typed_ast = types::check(ast)?;

    // Generate WASM
    let wasm = codegen::generate(typed_ast)?;

    Ok(wasm)
}
