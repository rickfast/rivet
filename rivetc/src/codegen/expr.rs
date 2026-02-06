use crate::{ast::Expr, Error, Result};
use wasm_encoder::Instruction;

/// Generate WASM instructions for an expression
pub fn generate_expr(_expr: &Expr) -> Result<Vec<Instruction<'static>>> {
    // TODO: Implement expression codegen
    Err(Error::internal("Expression codegen not yet implemented"))
}
