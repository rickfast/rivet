use std::collections::HashMap;
use crate::ast::{Type, Struct};

/// Symbol table for type checking
#[derive(Clone)]
pub struct TypeEnv {
    pub structs: HashMap<String, Struct>,
    pub functions: HashMap<String, FunctionSignature>,
    pub variables: Vec<HashMap<String, Type>>,
}

#[derive(Debug, Clone)]
pub struct FunctionSignature {
    pub params: Vec<(String, Type)>,
    pub return_type: Type,
    pub is_import: bool,
    pub is_export: bool,
}

impl TypeEnv {
    pub fn new() -> Self {
        Self {
            structs: HashMap::new(),
            functions: HashMap::new(),
            variables: vec![HashMap::new()],
        }
    }

    pub fn push_scope(&mut self) {
        self.variables.push(HashMap::new());
    }

    pub fn pop_scope(&mut self) {
        self.variables.pop();
    }

    pub fn define_variable(&mut self, name: String, ty: Type) {
        if let Some(scope) = self.variables.last_mut() {
            scope.insert(name, ty);
        }
    }

    pub fn lookup_variable(&self, name: &str) -> Option<&Type> {
        for scope in self.variables.iter().rev() {
            if let Some(ty) = scope.get(name) {
                return Some(ty);
            }
        }
        None
    }
}
