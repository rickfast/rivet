pub mod builder;

use crate::{ast::Module, Result};

/// Parse Rivet source code into an AST
pub fn parse(source: &str) -> Result<Module> {
    builder::parse_source(source)
}
