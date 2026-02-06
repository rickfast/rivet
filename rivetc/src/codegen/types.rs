use crate::ast::Type;
use wasm_encoder::ValType;

/// Map Rivet types to WASM types
pub fn to_wasm_type(_ty: &Type) -> ValType {
    // TODO: Implement proper type mapping with concrete type indices
    // For now, just return a placeholder
    ValType::I32
}

#[allow(dead_code)]
pub fn is_reference_type(ty: &Type) -> bool {
    matches!(ty, Type::Ref(_) | Type::Opt(_))
}
