use crate::{ast, Error, Result};
use std::collections::HashMap;
use wasm_encoder::{
    BlockType, CodeSection, CompositeType, EntityType, ExportKind, ExportSection,
    FieldType, FunctionSection, ImportSection, Instruction, StorageType, StructType,
    SubType, TypeSection, ValType,
};

pub struct CodegenContext {
    pub struct_types: HashMap<String, u32>,
    pub function_indices: HashMap<String, u32>,
    pub local_indices: HashMap<String, u32>,
}

impl CodegenContext {
    fn new() -> Self {
        Self {
            struct_types: HashMap::new(),
            function_indices: HashMap::new(),
            local_indices: HashMap::new(),
        }
    }
}

impl Clone for CodegenContext {
    fn clone(&self) -> Self {
        Self {
            struct_types: self.struct_types.clone(),
            function_indices: self.function_indices.clone(),
            local_indices: self.local_indices.clone(),
        }
    }
}

/// Generate WASM module from AST
pub fn generate_module(module: ast::Module) -> Result<Vec<u8>> {
    let mut wasm_module = wasm_encoder::Module::new();
    let mut ctx = CodegenContext::new();

    // Type section
    let mut types = TypeSection::new();

    // Collect struct names (for type checking, but not emitting struct types yet)
    for item in &module.items {
        if let ast::Item::Struct(s) = item {
            // For MVP, we're not emitting GC struct types
            // Just record them for type checking
            ctx.struct_types.insert(s.name.clone(), 0);
        }
    }

    // Function types and imports
    let mut func_type_idx = 0u32;
    let mut imports = ImportSection::new();
    let mut import_count = 0u32;

    for item in &module.items {
        if let ast::Item::ImportBlock(block) = item {
            for func in &block.functions {
                let params: Vec<ValType> = func
                    .params
                    .iter()
                    .map(|p| map_type(&p.ty))
                    .collect::<Result<_>>()?;

                let results = if func.return_type == ast::Type::Unit {
                    vec![]
                } else {
                    vec![map_type(&func.return_type)?]
                };

                types.ty().function(params.clone(), results.clone());

                imports.import(&block.module, &func.name, EntityType::Function(func_type_idx));

                ctx.function_indices
                    .insert(func.name.clone(), import_count);
                import_count += 1;
                func_type_idx += 1;
            }
        }
    }

    // Regular functions
    let mut function_section = FunctionSection::new();
    let mut func_count = import_count;

    for item in &module.items {
        if let ast::Item::Function(func) = item {
            let params: Vec<ValType> = func
                .params
                .iter()
                .map(|p| map_type(&p.ty))
                .collect::<Result<_>>()?;

            let results = if func.return_type == ast::Type::Unit {
                vec![]
            } else {
                vec![map_type(&func.return_type)?]
            };

            types.ty().function(params, results);
            function_section.function(func_type_idx);

            ctx.function_indices.insert(func.name.clone(), func_count);
            func_count += 1;
            func_type_idx += 1;
        }
    }

    // Exports
    let mut exports = ExportSection::new();
    for item in &module.items {
        if let ast::Item::Function(func) = item {
            if func.is_export {
                let func_idx = *ctx.function_indices.get(&func.name).ok_or_else(|| {
                    Error::codegen(format!("Function {} not found", func.name))
                })?;
                exports.export(&func.name, ExportKind::Func, func_idx);
            }
        }
    }

    // Code section
    let mut code_section = CodeSection::new();
    for item in &module.items {
        if let ast::Item::Function(func) = item {
            if let Some(body) = &func.body {
                let code = generate_function(&ctx, func, body)?;
                code_section.function(&code);
            }
        }
    }

    // Assemble module
    wasm_module.section(&types);
    if imports.len() > 0 {
        wasm_module.section(&imports);
    }
    if function_section.len() > 0 {
        wasm_module.section(&function_section);
    }
    if exports.len() > 0 {
        wasm_module.section(&exports);
    }
    if code_section.len() > 0 {
        wasm_module.section(&code_section);
    }

    Ok(wasm_module.finish())
}

fn generate_function(
    ctx: &CodegenContext,
    func: &ast::Function,
    body: &ast::Block,
) -> Result<wasm_encoder::Function> {
    let mut f = wasm_encoder::Function::new(vec![]);
    let mut local_ctx = ctx.clone();

    // Map parameters to local indices
    for (idx, param) in func.params.iter().enumerate() {
        local_ctx
            .local_indices
            .insert(param.name.clone(), idx as u32);
    }

    // Generate body
    generate_block(&local_ctx, &mut f, body)?;

    // End instruction
    if func.return_type == ast::Type::Unit {
        f.instruction(&Instruction::End);
    }

    Ok(f)
}

fn generate_block(
    ctx: &CodegenContext,
    f: &mut wasm_encoder::Function,
    block: &ast::Block,
) -> Result<()> {
    for stmt in &block.statements {
        generate_statement(ctx, f, stmt)?;
    }
    Ok(())
}

fn generate_statement(
    ctx: &CodegenContext,
    f: &mut wasm_encoder::Function,
    stmt: &ast::Statement,
) -> Result<()> {
    match stmt {
        ast::Statement::Let { value, .. } => {
            generate_expr(ctx, f, value)?;
            f.instruction(&Instruction::Drop);
            Ok(())
        }
        ast::Statement::Return { value, .. } => {
            if let Some(expr) = value {
                generate_expr(ctx, f, expr)?;
                f.instruction(&Instruction::Return);
            }
            Ok(())
        }
        ast::Statement::Expr(expr) => {
            generate_expr(ctx, f, expr)?;
            f.instruction(&Instruction::Drop);
            Ok(())
        }
    }
}

fn generate_expr(
    ctx: &CodegenContext,
    f: &mut wasm_encoder::Function,
    expr: &ast::Expr,
) -> Result<()> {
    match expr {
        ast::Expr::IntLiteral { value, .. } => {
            f.instruction(&Instruction::I32Const(*value as i32));
            Ok(())
        }
        ast::Expr::FloatLiteral { value, .. } => {
            f.instruction(&Instruction::F64Const(*value));
            Ok(())
        }
        ast::Expr::BoolLiteral { value, .. } => {
            f.instruction(&Instruction::I32Const(if *value { 1 } else { 0 }));
            Ok(())
        }
        ast::Expr::Identifier { name, .. } => {
            let local_idx = ctx
                .local_indices
                .get(name)
                .ok_or_else(|| Error::codegen(format!("Unknown variable: {}", name)))?;
            f.instruction(&Instruction::LocalGet(*local_idx));
            Ok(())
        }
        ast::Expr::Binary {
            op, left, right, ..
        } => {
            generate_expr(ctx, f, left)?;
            generate_expr(ctx, f, right)?;

            match op {
                ast::BinaryOp::Add => f.instruction(&Instruction::I32Add),
                ast::BinaryOp::Sub => f.instruction(&Instruction::I32Sub),
                ast::BinaryOp::Mul => f.instruction(&Instruction::I32Mul),
                ast::BinaryOp::Div => f.instruction(&Instruction::I32DivS),
                ast::BinaryOp::Mod => f.instruction(&Instruction::I32RemS),
                ast::BinaryOp::Eq => f.instruction(&Instruction::I32Eq),
                ast::BinaryOp::Ne => f.instruction(&Instruction::I32Ne),
                ast::BinaryOp::Lt => f.instruction(&Instruction::I32LtS),
                ast::BinaryOp::Le => f.instruction(&Instruction::I32LeS),
                ast::BinaryOp::Gt => f.instruction(&Instruction::I32GtS),
                ast::BinaryOp::Ge => f.instruction(&Instruction::I32GeS),
                ast::BinaryOp::And => f.instruction(&Instruction::I32And),
                ast::BinaryOp::Or => f.instruction(&Instruction::I32Or),
            };

            Ok(())
        }
        ast::Expr::Unary { op, operand, .. } => {
            match op {
                ast::UnaryOp::Neg => {
                    f.instruction(&Instruction::I32Const(0));
                    generate_expr(ctx, f, operand)?;
                    f.instruction(&Instruction::I32Sub);
                }
                ast::UnaryOp::Not => {
                    generate_expr(ctx, f, operand)?;
                    f.instruction(&Instruction::I32Eqz);
                }
            }

            Ok(())
        }
        ast::Expr::Call { function, args, .. } => {
            for arg in args {
                generate_expr(ctx, f, arg)?;
            }

            let func_idx = ctx
                .function_indices
                .get(function)
                .ok_or_else(|| Error::codegen(format!("Unknown function: {}", function)))?;
            f.instruction(&Instruction::Call(*func_idx));

            Ok(())
        }
        ast::Expr::If {
            condition,
            then_block,
            else_block,
            ..
        } => {
            generate_expr(ctx, f, condition)?;

            f.instruction(&Instruction::If(BlockType::Empty));
            generate_block(ctx, f, then_block)?;

            if let Some(else_blk) = else_block {
                f.instruction(&Instruction::Else);
                generate_block(ctx, f, else_blk)?;
            }

            f.instruction(&Instruction::End);
            Ok(())
        }
        ast::Expr::Block(block) => {
            generate_block(ctx, f, block)?;
            Ok(())
        }
        _ => Err(Error::codegen(format!(
            "Expression type not yet fully implemented in codegen"
        ))),
    }
}

fn map_type(ty: &ast::Type) -> Result<ValType> {
    match ty {
        ast::Type::I32 => Ok(ValType::I32),
        ast::Type::I64 => Ok(ValType::I64),
        ast::Type::F32 => Ok(ValType::F32),
        ast::Type::F64 => Ok(ValType::F64),
        ast::Type::Bool => Ok(ValType::I32),
        ast::Type::Unit => Err(Error::codegen("Unit type cannot be mapped to ValType")),
        ast::Type::Ref(_) | ast::Type::Named(_) | ast::Type::Opt(_) => {
            Err(Error::codegen("Reference types not yet fully supported"))
        }
    }
}

fn map_field_type(ty: &ast::Type) -> Result<ValType> {
    map_type(ty)
}
