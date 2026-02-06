use crate::{
    ast::*,
    error::Span,
    types::env::{FunctionSignature, TypeEnv},
    Error, Result,
};
use std::collections::HashMap;

/// Type check a module
pub fn check(mut module: Module) -> Result<Module> {
    let mut env = TypeEnv::new();

    // First pass: collect struct and function definitions
    for item in &module.items {
        match item {
            Item::Struct(s) => {
                env.structs.insert(s.name.clone(), s.clone());
            }
            Item::ImportBlock(block) => {
                for func in &block.functions {
                    env.functions.insert(
                        func.name.clone(),
                        FunctionSignature {
                            params: func.params.iter().map(|p| (p.name.clone(), p.ty.clone())).collect(),
                            return_type: func.return_type.clone(),
                            is_import: true,
                            is_export: false,
                        },
                    );
                }
            }
            Item::Function(func) => {
                env.functions.insert(
                    func.name.clone(),
                    FunctionSignature {
                        params: func.params.iter().map(|p| (p.name.clone(), p.ty.clone())).collect(),
                        return_type: func.return_type.clone(),
                        is_import: false,
                        is_export: func.is_export,
                    },
                );
            }
        }
    }

    // Second pass: type check function bodies
    for item in &mut module.items {
        if let Item::Function(func) = item {
            if let Some(body) = &func.body {
                check_function(&env, func, body)?;
            }
        }
    }

    Ok(module)
}

fn check_function(env: &TypeEnv, func: &Function, body: &Block) -> Result<()> {
    let mut local_env = env.clone();

    // Add parameters to scope
    for param in &func.params {
        let resolved_type = resolve_type(&env, &param.ty)?;
        local_env.define_variable(param.name.clone(), resolved_type);
    }

    // Check function body
    let body_type = check_block(&local_env, body)?;

    // Verify return type matches
    let expected_return = resolve_type(&env, &func.return_type)?;
    if !types_compatible(&body_type, &expected_return) {
        return Err(Error::type_error(format!(
            "Function {} returns {:?} but expected {:?}",
            func.name, body_type, expected_return
        )));
    }

    Ok(())
}

fn check_block(env: &TypeEnv, block: &Block) -> Result<Type> {
    let mut local_env = env.clone();
    local_env.push_scope();

    let mut last_type = Type::Unit;

    for stmt in &block.statements {
        last_type = check_statement(&mut local_env, stmt)?;
    }

    local_env.pop_scope();
    Ok(last_type)
}

fn check_statement(env: &mut TypeEnv, stmt: &Statement) -> Result<Type> {
    match stmt {
        Statement::Let { name, ty, value, span } => {
            let value_type = check_expr(env, value)?;

            let expected_type = if let Some(ty) = ty {
                resolve_type(env, ty)?
            } else {
                value_type.clone()
            };

            if !types_compatible(&value_type, &expected_type) {
                return Err(Error::type_error_at(
                    format!("Type mismatch in let binding: expected {:?}, got {:?}", expected_type, value_type),
                    span.clone().unwrap_or(Span::new(0, 0, 0))
                ));
            }

            env.define_variable(name.clone(), expected_type);
            Ok(Type::Unit)
        }
        Statement::Return { value, .. } => {
            if let Some(expr) = value {
                check_expr(env, expr)
            } else {
                Ok(Type::Unit)
            }
        }
        Statement::Expr(expr) => check_expr(env, expr),
    }
}

fn check_expr(env: &TypeEnv, expr: &Expr) -> Result<Type> {
    match expr {
        Expr::IntLiteral { .. } => Ok(Type::I32),
        Expr::FloatLiteral { .. } => Ok(Type::F64),
        Expr::BoolLiteral { .. } => Ok(Type::Bool),
        Expr::Identifier { name, span } => {
            env.lookup_variable(name)
                .cloned()
                .ok_or_else(|| Error::type_error_at(
                    format!("Undefined variable: {}", name),
                    span.clone().unwrap_or(Span::new(0, 0, 0))
                ))
        }
        Expr::Binary { op, left, right, span } => {
            let left_ty = check_expr(env, left)?;
            let right_ty = check_expr(env, right)?;

            match op {
                BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Mod => {
                    if !left_ty.is_numeric() || !right_ty.is_numeric() {
                        return Err(Error::type_error_at(
                            format!("Arithmetic operation requires numeric types, got {:?} and {:?}", left_ty, right_ty),
                            span.clone().unwrap_or(Span::new(0, 0, 0))
                        ));
                    }
                    if !types_compatible(&left_ty, &right_ty) {
                        return Err(Error::type_error_at(
                            format!("Type mismatch in arithmetic operation: {:?} vs {:?}", left_ty, right_ty),
                            span.clone().unwrap_or(Span::new(0, 0, 0))
                        ));
                    }
                    Ok(left_ty)
                }
                BinaryOp::Eq | BinaryOp::Ne | BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge => {
                    if !types_compatible(&left_ty, &right_ty) {
                        return Err(Error::type_error_at(
                            format!("Type mismatch in comparison: {:?} vs {:?}", left_ty, right_ty),
                            span.clone().unwrap_or(Span::new(0, 0, 0))
                        ));
                    }
                    Ok(Type::Bool)
                }
                BinaryOp::And | BinaryOp::Or => {
                    if left_ty != Type::Bool || right_ty != Type::Bool {
                        return Err(Error::type_error_at(
                            "Logical operations require boolean operands",
                            span.clone().unwrap_or(Span::new(0, 0, 0))
                        ));
                    }
                    Ok(Type::Bool)
                }
            }
        }
        Expr::Unary { op, operand, span } => {
            let operand_ty = check_expr(env, operand)?;
            match op {
                UnaryOp::Neg => {
                    if !operand_ty.is_numeric() {
                        return Err(Error::type_error_at(
                            "Negation requires numeric type",
                            span.clone().unwrap_or(Span::new(0, 0, 0))
                        ));
                    }
                    Ok(operand_ty)
                }
                UnaryOp::Not => {
                    if operand_ty != Type::Bool {
                        return Err(Error::type_error_at(
                            "Logical NOT requires boolean type",
                            span.clone().unwrap_or(Span::new(0, 0, 0))
                        ));
                    }
                    Ok(Type::Bool)
                }
            }
        }
        Expr::Call { function, args, span } => {
            let sig = env.functions.get(function)
                .ok_or_else(|| Error::type_error_at(
                    format!("Undefined function: {}", function),
                    span.clone().unwrap_or(Span::new(0, 0, 0))
                ))?;

            if args.len() != sig.params.len() {
                return Err(Error::type_error_at(
                    format!("Function {} expects {} arguments, got {}", function, sig.params.len(), args.len()),
                    span.clone().unwrap_or(Span::new(0, 0, 0))
                ));
            }

            for (arg, (_, param_ty)) in args.iter().zip(sig.params.iter()) {
                let arg_ty = check_expr(env, arg)?;
                if !types_compatible(&arg_ty, param_ty) {
                    return Err(Error::type_error_at(
                        format!("Argument type mismatch: expected {:?}, got {:?}", param_ty, arg_ty),
                        span.clone().unwrap_or(Span::new(0, 0, 0))
                    ));
                }
            }

            Ok(sig.return_type.clone())
        }
        Expr::FieldAccess { object, field, span } => {
            let obj_ty = check_expr(env, object)?;

            let struct_name = match obj_ty {
                Type::Ref(name) => name,
                Type::Named(name) => name,
                _ => return Err(Error::type_error_at(
                    format!("Cannot access field on non-struct type {:?}", obj_ty),
                    span.clone().unwrap_or(Span::new(0, 0, 0))
                )),
            };

            let struct_def = env.structs.get(&struct_name)
                .ok_or_else(|| Error::type_error_at(
                    format!("Unknown struct type: {}", struct_name),
                    span.clone().unwrap_or(Span::new(0, 0, 0))
                ))?;

            let field_def = struct_def.fields.iter()
                .find(|f| f.name == *field)
                .ok_or_else(|| Error::type_error_at(
                    format!("Struct {} has no field {}", struct_name, field),
                    span.clone().unwrap_or(Span::new(0, 0, 0))
                ))?;

            resolve_type(env, &field_def.ty)
        }
        Expr::StructLiteral { name, fields, span } => {
            let struct_def = env.structs.get(name)
                .ok_or_else(|| Error::type_error_at(
                    format!("Unknown struct type: {}", name),
                    span.clone().unwrap_or(Span::new(0, 0, 0))
                ))?;

            // Check all required fields are provided
            let provided_fields: HashMap<_, _> = fields.iter()
                .map(|(n, _)| (n.as_str(), ()))
                .collect();

            for field_def in &struct_def.fields {
                if !provided_fields.contains_key(field_def.name.as_str()) {
                    return Err(Error::type_error_at(
                        format!("Missing field {} in struct literal", field_def.name),
                        span.clone().unwrap_or(Span::new(0, 0, 0))
                    ));
                }
            }

            // Check field types
            for (field_name, field_value) in fields {
                let field_def = struct_def.fields.iter()
                    .find(|f| f.name == *field_name)
                    .ok_or_else(|| Error::type_error_at(
                        format!("Unknown field {} in struct {}", field_name, name),
                        span.clone().unwrap_or(Span::new(0, 0, 0))
                    ))?;

                let value_ty = check_expr(env, field_value)?;
                let expected_ty = resolve_type(env, &field_def.ty)?;

                if !types_compatible(&value_ty, &expected_ty) {
                    return Err(Error::type_error_at(
                        format!("Field {} has type {:?}, but got {:?}", field_name, expected_ty, value_ty),
                        span.clone().unwrap_or(Span::new(0, 0, 0))
                    ));
                }
            }

            Ok(Type::Named(name.clone()))
        }
        Expr::GcAlloc { inner, span } => {
            let inner_ty = check_expr(env, inner)?;

            match inner_ty {
                Type::Named(name) => Ok(Type::Ref(name)),
                _ => Err(Error::type_error_at(
                    "GC allocation requires a struct literal",
                    span.clone().unwrap_or(Span::new(0, 0, 0))
                )),
            }
        }
        Expr::If { condition, then_block, else_block, span } => {
            let cond_ty = check_expr(env, condition)?;
            if cond_ty != Type::Bool {
                return Err(Error::type_error_at(
                    "If condition must be boolean",
                    span.clone().unwrap_or(Span::new(0, 0, 0))
                ));
            }

            let then_ty = check_block(env, then_block)?;

            if let Some(else_blk) = else_block {
                let else_ty = check_block(env, else_blk)?;
                if !types_compatible(&then_ty, &else_ty) {
                    return Err(Error::type_error_at(
                        format!("If branches have incompatible types: {:?} vs {:?}", then_ty, else_ty),
                        span.clone().unwrap_or(Span::new(0, 0, 0))
                    ));
                }
                Ok(then_ty)
            } else {
                // If without else always returns unit
                Ok(Type::Unit)
            }
        }
        Expr::Match { scrutinee, arms, span } => {
            let scrutinee_ty = check_expr(env, scrutinee)?;

            // Ensure scrutinee is an optional type
            let inner_ty = match &scrutinee_ty {
                Type::Opt(inner) => inner.as_ref().clone(),
                _ => return Err(Error::type_error_at(
                    "Match expression requires optional type",
                    span.clone().unwrap_or(Span::new(0, 0, 0))
                )),
            };

            // Check exhaustiveness
            let has_some = arms.iter().any(|arm| matches!(arm.pattern, Pattern::Some { .. }));
            let has_none = arms.iter().any(|arm| matches!(arm.pattern, Pattern::None { .. } | Pattern::Wildcard { .. }));

            if !has_some || !has_none {
                return Err(Error::type_error_at(
                    "Match must be exhaustive: requires both some and none patterns",
                    span.clone().unwrap_or(Span::new(0, 0, 0))
                ));
            }

            // Check each arm and verify all return compatible types
            let mut result_ty = None;

            for arm in arms {
                let mut arm_env = env.clone();

                // Bind pattern variable if present
                if let Pattern::Some { name, .. } = &arm.pattern {
                    arm_env.define_variable(name.clone(), inner_ty.clone());
                }

                let arm_ty = check_expr(&arm_env, &arm.body)?;

                if let Some(expected) = &result_ty {
                    if !types_compatible(&arm_ty, expected) {
                        return Err(Error::type_error_at(
                            format!("Match arms have incompatible types: {:?} vs {:?}", expected, arm_ty),
                            span.clone().unwrap_or(Span::new(0, 0, 0))
                        ));
                    }
                } else {
                    result_ty = Some(arm_ty);
                }
            }

            Ok(result_ty.unwrap_or(Type::Unit))
        }
        Expr::Some { value, .. } => {
            let value_ty = check_expr(env, value)?;
            Ok(Type::Opt(Box::new(value_ty)))
        }
        Expr::None { .. } => {
            // We can't infer the inner type from none alone
            // In a real implementation, we'd need type inference or explicit annotation
            Err(Error::type_error("Cannot infer type of 'none' without context"))
        }
        Expr::Unwrap { value, span } => {
            let value_ty = check_expr(env, value)?;

            match value_ty {
                Type::Opt(inner) => Ok(*inner),
                _ => Err(Error::type_error_at(
                    "Unwrap operator requires optional type",
                    span.clone().unwrap_or(Span::new(0, 0, 0))
                )),
            }
        }
        Expr::Block(block) => check_block(env, block),
    }
}

fn resolve_type(env: &TypeEnv, ty: &Type) -> Result<Type> {
    match ty {
        Type::Named(name) => {
            // Check if this is a struct name
            if env.structs.contains_key(name) {
                Ok(Type::Named(name.clone()))
            } else {
                Err(Error::type_error(format!("Unknown type: {}", name)))
            }
        }
        Type::Opt(inner) => Ok(Type::Opt(Box::new(resolve_type(env, inner)?))),
        Type::Ref(name) => {
            if env.structs.contains_key(name) {
                Ok(Type::Ref(name.clone()))
            } else {
                Err(Error::type_error(format!("Unknown type: {}", name)))
            }
        }
        _ => Ok(ty.clone()),
    }
}

fn types_compatible(actual: &Type, expected: &Type) -> bool {
    match (actual, expected) {
        (Type::Named(a), Type::Named(b)) => a == b,
        (Type::Ref(a), Type::Ref(b)) => a == b,
        (Type::Opt(a), Type::Opt(b)) => types_compatible(a, b),
        (a, b) => a == b,
    }
}
