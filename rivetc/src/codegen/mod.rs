pub mod types;
pub mod expr;
pub mod module;

use crate::{ast::Module, Result};

/// Generate WASM binary from typed AST
pub fn generate(module: Module) -> Result<Vec<u8>> {
    module::generate_module(module)
}
