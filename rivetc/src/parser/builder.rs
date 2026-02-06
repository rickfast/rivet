use crate::{ast::*, error::Span, Error, Result};
use pest::Parser;
use pest_derive::Parser;

#[derive(Parser)]
#[grammar = "rivet.pest"]
pub struct RivetParser;

pub fn parse_source(source: &str) -> Result<Module> {
    let pairs = RivetParser::parse(Rule::module, source)
        .map_err(|e| Error::parse(format!("Parse error: {}", e)))?;

    let mut items = Vec::new();

    for pair in pairs {
        match pair.as_rule() {
            Rule::module => {
                for inner in pair.into_inner() {
                    match inner.as_rule() {
                        Rule::struct_decl => items.push(Item::Struct(parse_struct(inner)?)),
                        Rule::import_block => items.push(Item::ImportBlock(parse_import_block(inner)?)),
                        Rule::function_decl => items.push(Item::Function(parse_function(inner)?)),
                        Rule::EOI => {}
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    Ok(Module { items })
}

fn parse_struct(pair: pest::iterators::Pair<Rule>) -> Result<Struct> {
    let span = get_span(&pair);
    let mut inner = pair.into_inner();

    let name = inner.next().unwrap().as_str().to_string();
    let field_list = inner.next().unwrap();

    let mut fields = Vec::new();
    for field_pair in field_list.into_inner() {
        if field_pair.as_rule() == Rule::field {
            fields.push(parse_field(field_pair)?);
        }
    }

    Ok(Struct { name, fields, span: Some(span) })
}

fn parse_field(pair: pest::iterators::Pair<Rule>) -> Result<Field> {
    let span = get_span(&pair);
    let mut inner = pair.into_inner();

    let mut mutable = false;
    let mut next = inner.next().unwrap();

    // Check if the first token is "mut"
    if next.as_str() == "mut" {
        mutable = true;
        next = inner.next().unwrap();
    }

    let name = next.as_str().to_string();
    let ty = parse_type(inner.next().unwrap())?;

    Ok(Field { name, ty, mutable, span: Some(span) })
}

fn parse_import_block(pair: pest::iterators::Pair<Rule>) -> Result<ImportBlock> {
    let span = get_span(&pair);
    let mut inner = pair.into_inner();

    let module_str = inner.next().unwrap().as_str();
    // Remove quotes from string literal
    let module = module_str[1..module_str.len()-1].to_string();

    let mut functions = Vec::new();
    for fn_pair in inner {
        if fn_pair.as_rule() == Rule::import_fn {
            functions.push(parse_import_fn(fn_pair)?);
        }
    }

    Ok(ImportBlock { module, functions, span: Some(span) })
}

fn parse_import_fn(pair: pest::iterators::Pair<Rule>) -> Result<ImportFunction> {
    let span = get_span(&pair);
    let mut inner = pair.into_inner();

    let name = inner.next().unwrap().as_str().to_string();
    let param_list = inner.next().unwrap();
    let params = parse_param_list(param_list)?;

    let return_type = if let Some(type_pair) = inner.next() {
        parse_type(type_pair)?
    } else {
        Type::Unit
    };

    Ok(ImportFunction { name, params, return_type, span: Some(span) })
}

fn parse_function(pair: pest::iterators::Pair<Rule>) -> Result<Function> {
    let span = get_span(&pair);
    let mut inner = pair.into_inner();

    let mut is_export = false;
    let mut next = inner.next().unwrap();

    // Check if wasm export
    if next.as_str() == "wasm" {
        is_export = true;
        inner.next(); // Skip "export"
        next = inner.next().unwrap(); // Get function name
    }

    let name = next.as_str().to_string();
    let param_list = inner.next().unwrap();
    let params = parse_param_list(param_list)?;

    let mut return_type = Type::Unit;
    let mut body = None;

    // Parse remaining items (return type and/or body)
    for item in inner {
        match item.as_rule() {
            Rule::type_expr => {
                return_type = parse_type(item)?;
            }
            Rule::block => {
                body = Some(parse_block(item)?);
            }
            _ => {}
        }
    }

    Ok(Function { name, params, return_type, body, is_export, span: Some(span) })
}

fn parse_param_list(pair: pest::iterators::Pair<Rule>) -> Result<Vec<Param>> {
    let mut params = Vec::new();
    for param_pair in pair.into_inner() {
        if param_pair.as_rule() == Rule::param {
            params.push(parse_param(param_pair)?);
        }
    }
    Ok(params)
}

fn parse_param(pair: pest::iterators::Pair<Rule>) -> Result<Param> {
    let span = get_span(&pair);
    let mut inner = pair.into_inner();

    let name = inner.next().unwrap().as_str().to_string();
    let ty = parse_type(inner.next().unwrap())?;

    Ok(Param { name, ty, span: Some(span) })
}

fn parse_type(pair: pest::iterators::Pair<Rule>) -> Result<Type> {
    let inner = pair.into_inner().next().unwrap();

    match inner.as_rule() {
        Rule::type_opt => {
            let inner_type = parse_type(inner.into_inner().next().unwrap())?;
            Ok(Type::Opt(Box::new(inner_type)))
        }
        Rule::type_ref => {
            let inner_type = parse_type(inner.into_inner().next().unwrap())?;
            if let Type::Named(name) = inner_type {
                Ok(Type::Ref(name))
            } else {
                Err(Error::parse("ref must be followed by a named type"))
            }
        }
        Rule::type_primitive => {
            match inner.as_str() {
                "i32" => Ok(Type::I32),
                "i64" => Ok(Type::I64),
                "f32" => Ok(Type::F32),
                "f64" => Ok(Type::F64),
                "bool" => Ok(Type::Bool),
                _ => Err(Error::parse(format!("Unknown primitive type: {}", inner.as_str()))),
            }
        }
        Rule::type_named => {
            Ok(Type::Named(inner.as_str().to_string()))
        }
        Rule::type_primary => {
            parse_type(inner)
        }
        _ => Err(Error::parse(format!("Unexpected type rule: {:?}", inner.as_rule()))),
    }
}

fn parse_block(pair: pest::iterators::Pair<Rule>) -> Result<Block> {
    let span = get_span(&pair);
    let mut statements = Vec::new();

    for item in pair.into_inner() {
        match item.as_rule() {
            Rule::let_stmt => statements.push(parse_let_stmt(item)?),
            Rule::return_stmt => statements.push(parse_return_stmt(item)?),
            Rule::expr_stmt => statements.push(Statement::Expr(parse_expr(item.into_inner().next().unwrap())?)),
            Rule::expr => {
                // This is the final expression in the block (implicit return)
                statements.push(Statement::Expr(parse_expr(item)?));
            }
            _ => {}
        }
    }

    Ok(Block { statements, span: Some(span) })
}

fn parse_let_stmt(pair: pest::iterators::Pair<Rule>) -> Result<Statement> {
    let span = get_span(&pair);
    let mut inner = pair.into_inner();

    let name = inner.next().unwrap().as_str().to_string();

    let mut ty = None;
    let mut value_pair = inner.next().unwrap();

    // Check if there's a type annotation
    if value_pair.as_rule() == Rule::type_expr {
        ty = Some(parse_type(value_pair)?);
        value_pair = inner.next().unwrap();
    }

    let value = parse_expr(value_pair)?;

    Ok(Statement::Let { name, ty, value, span: Some(span) })
}

fn parse_return_stmt(pair: pest::iterators::Pair<Rule>) -> Result<Statement> {
    let span = get_span(&pair);
    let mut inner = pair.into_inner();

    let value = if let Some(expr_pair) = inner.next() {
        Some(parse_expr(expr_pair)?)
    } else {
        None
    };

    Ok(Statement::Return { value, span: Some(span) })
}

fn parse_expr(pair: pest::iterators::Pair<Rule>) -> Result<Expr> {
    match pair.as_rule() {
        Rule::expr | Rule::logical_or | Rule::logical_and | Rule::equality |
        Rule::comparison | Rule::additive | Rule::multiplicative => {
            parse_binary_expr(pair)
        }
        Rule::unary => parse_unary_expr(pair),
        Rule::postfix => parse_postfix_expr(pair),
        Rule::int_literal => {
            let span = get_span(&pair);
            let value = pair.as_str().parse::<i64>()
                .map_err(|_| Error::parse("Invalid integer literal"))?;
            Ok(Expr::IntLiteral { value, span: Some(span) })
        }
        Rule::float_literal => {
            let span = get_span(&pair);
            let value = pair.as_str().parse::<f64>()
                .map_err(|_| Error::parse("Invalid float literal"))?;
            Ok(Expr::FloatLiteral { value, span: Some(span) })
        }
        Rule::bool_literal => {
            let span = get_span(&pair);
            let value = pair.as_str() == "true";
            Ok(Expr::BoolLiteral { value, span: Some(span) })
        }
        Rule::identifier => {
            let span = get_span(&pair);
            Ok(Expr::Identifier { name: pair.as_str().to_string(), span: Some(span) })
        }
        Rule::none_literal => {
            let span = get_span(&pair);
            Ok(Expr::None { span: Some(span) })
        }
        Rule::some_expr => {
            let span = get_span(&pair);
            let value = parse_expr(pair.into_inner().next().unwrap())?;
            Ok(Expr::Some { value: Box::new(value), span: Some(span) })
        }
        Rule::gc_alloc => {
            let span = get_span(&pair);
            let inner = parse_expr(pair.into_inner().next().unwrap())?;
            Ok(Expr::GcAlloc { inner: Box::new(inner), span: Some(span) })
        }
        Rule::struct_literal => parse_struct_literal(pair),
        Rule::if_expr => parse_if_expr(pair),
        Rule::match_expr => parse_match_expr(pair),
        Rule::call_expr => parse_call_expr(pair),
        Rule::paren_expr => {
            parse_expr(pair.into_inner().next().unwrap())
        }
        Rule::block_expr => {
            let block = parse_block(pair.into_inner().next().unwrap())?;
            Ok(Expr::Block(block))
        }
        _ => Err(Error::parse(format!("Unexpected expression rule: {:?}", pair.as_rule()))),
    }
}

fn parse_binary_expr(pair: pest::iterators::Pair<Rule>) -> Result<Expr> {
    // For binary expressions with our grammar structure,
    // Pest gives us: first_operand ~ (operator ~ operand)*
    // But the structure is nested based on precedence

    let rule = pair.as_rule();
    let pairs: Vec<_> = pair.into_inner().collect();

    if pairs.is_empty() {
        return Err(Error::parse("Empty binary expression"));
    }

    if pairs.len() == 1 {
        // Single operand, no operator - recurse to next precedence level
        return parse_expr(pairs[0].clone());
    }

    // We have multiple elements. Pest with operator rules like:
    // `additive = { multiplicative ~ (("+" | "-") ~ multiplicative)* }`
    // gives us pairs in a flattened list where operators appear as text

    // Build left-to-right
    let mut result = parse_expr(pairs[0].clone())?;

    let mut i = 1;
    while i < pairs.len() {
        // The next pair should contain our operator and operand
        // But Pest might nest them, so let's check the string
        let text = pairs[i].as_str();

        // Try to match as operator first
        let maybe_op = match text {
            "+" => Some(BinaryOp::Add),
            "-" => Some(BinaryOp::Sub),
            "*" => Some(BinaryOp::Mul),
            "/" => Some(BinaryOp::Div),
            "%" => Some(BinaryOp::Mod),
            "==" => Some(BinaryOp::Eq),
            "!=" => Some(BinaryOp::Ne),
            "<" => Some(BinaryOp::Lt),
            "<=" => Some(BinaryOp::Le),
            ">" => Some(BinaryOp::Gt),
            ">=" => Some(BinaryOp::Ge),
            "&&" => Some(BinaryOp::And),
            "||" => Some(BinaryOp::Or),
            _ => None,
        };

        if let Some(op) = maybe_op {
            // Found operator, next should be operand
            i += 1;
            if i >= pairs.len() {
                return Err(Error::parse("Missing right operand after operator"));
            }
            let right = parse_expr(pairs[i].clone())?;
            let span = result.span().clone();
            result = Expr::Binary {
                op,
                left: Box::new(result),
                right: Box::new(right),
                span,
            };
            i += 1;
        } else {
            // Not an operator - might be a nested expression
            // This happens when there's only one term
            return parse_expr(pairs[i].clone());
        }
    }

    Ok(result)
}

fn parse_unary_expr(pair: pest::iterators::Pair<Rule>) -> Result<Expr> {
    let span = get_span(&pair);
    let mut inner = pair.into_inner();
    let first = inner.next().unwrap();

    match first.as_str() {
        "!" => {
            let operand = parse_unary_expr(inner.next().unwrap())?;
            Ok(Expr::Unary {
                op: UnaryOp::Not,
                operand: Box::new(operand),
                span: Some(span),
            })
        }
        "-" => {
            let operand = parse_unary_expr(inner.next().unwrap())?;
            Ok(Expr::Unary {
                op: UnaryOp::Neg,
                operand: Box::new(operand),
                span: Some(span),
            })
        }
        _ => parse_postfix_expr(first),
    }
}

fn parse_postfix_expr(pair: pest::iterators::Pair<Rule>) -> Result<Expr> {
    let mut inner = pair.into_inner();
    let mut expr = parse_expr(inner.next().unwrap())?;

    for op in inner {
        let span = expr.span().clone();
        match op.as_rule() {
            Rule::field_access => {
                let field = op.into_inner().next().unwrap().as_str().to_string();
                expr = Expr::FieldAccess {
                    object: Box::new(expr),
                    field,
                    span,
                };
            }
            Rule::unwrap_op => {
                expr = Expr::Unwrap {
                    value: Box::new(expr),
                    span,
                };
            }
            _ => {}
        }
    }

    Ok(expr)
}

fn parse_struct_literal(pair: pest::iterators::Pair<Rule>) -> Result<Expr> {
    let span = get_span(&pair);
    let mut inner = pair.into_inner();

    let name = inner.next().unwrap().as_str().to_string();
    let field_init_list = inner.next().unwrap();

    let mut fields = Vec::new();
    for field_init in field_init_list.into_inner() {
        let mut init_inner = field_init.into_inner();
        let field_name = init_inner.next().unwrap().as_str().to_string();
        let field_value = parse_expr(init_inner.next().unwrap())?;
        fields.push((field_name, field_value));
    }

    Ok(Expr::StructLiteral { name, fields, span: Some(span) })
}

fn parse_if_expr(pair: pest::iterators::Pair<Rule>) -> Result<Expr> {
    let span = get_span(&pair);
    let mut inner = pair.into_inner();

    let condition = parse_expr(inner.next().unwrap())?;
    let then_block = parse_block(inner.next().unwrap())?;

    let else_block = if let Some(else_part) = inner.next() {
        match else_part.as_rule() {
            Rule::block => Some(parse_block(else_part)?),
            Rule::if_expr => {
                // Convert if to a block containing the if expression
                let if_expr = parse_if_expr(else_part)?;
                Some(Block {
                    statements: vec![Statement::Expr(if_expr)],
                    span: None,
                })
            }
            _ => None,
        }
    } else {
        None
    };

    Ok(Expr::If {
        condition: Box::new(condition),
        then_block,
        else_block,
        span: Some(span),
    })
}

fn parse_match_expr(pair: pest::iterators::Pair<Rule>) -> Result<Expr> {
    let span = get_span(&pair);
    let mut inner = pair.into_inner();

    let scrutinee = parse_expr(inner.next().unwrap())?;
    let mut arms = Vec::new();

    for arm_pair in inner {
        if arm_pair.as_rule() == Rule::match_arm {
            arms.push(parse_match_arm(arm_pair)?);
        }
    }

    Ok(Expr::Match {
        scrutinee: Box::new(scrutinee),
        arms,
        span: Some(span),
    })
}

fn parse_match_arm(pair: pest::iterators::Pair<Rule>) -> Result<MatchArm> {
    let span = get_span(&pair);
    let mut inner = pair.into_inner();

    let pattern = parse_pattern(inner.next().unwrap())?;
    let body_pair = inner.next().unwrap();

    let body = match body_pair.as_rule() {
        Rule::block => Expr::Block(parse_block(body_pair)?),
        Rule::expr => parse_expr(body_pair)?,
        _ => return Err(Error::parse("Invalid match arm body")),
    };

    Ok(MatchArm { pattern, body, span: Some(span) })
}

fn parse_pattern(pair: pest::iterators::Pair<Rule>) -> Result<Pattern> {
    let inner = pair.into_inner().next().unwrap();
    let span = get_span(&inner);

    match inner.as_rule() {
        Rule::pattern_some => {
            let name = inner.into_inner().next().unwrap().as_str().to_string();
            Ok(Pattern::Some { name, span: Some(span) })
        }
        Rule::pattern_none => {
            Ok(Pattern::None { span: Some(span) })
        }
        Rule::pattern_wildcard => {
            Ok(Pattern::Wildcard { span: Some(span) })
        }
        _ => Err(Error::parse(format!("Unknown pattern: {:?}", inner.as_rule()))),
    }
}

fn parse_call_expr(pair: pest::iterators::Pair<Rule>) -> Result<Expr> {
    let span = get_span(&pair);
    let mut inner = pair.into_inner();

    let function = inner.next().unwrap().as_str().to_string();
    let arg_list = inner.next().unwrap();

    let mut args = Vec::new();
    for arg in arg_list.into_inner() {
        args.push(parse_expr(arg)?);
    }

    Ok(Expr::Call { function, args, span: Some(span) })
}

fn get_span(pair: &pest::iterators::Pair<Rule>) -> Span {
    let (line, col) = pair.line_col();
    Span::new(line, col, pair.as_str().len())
}

impl Expr {
    pub fn span(&self) -> &Option<Span> {
        match self {
            Expr::IntLiteral { span, .. } => span,
            Expr::FloatLiteral { span, .. } => span,
            Expr::BoolLiteral { span, .. } => span,
            Expr::Identifier { span, .. } => span,
            Expr::Binary { span, .. } => span,
            Expr::Unary { span, .. } => span,
            Expr::Call { span, .. } => span,
            Expr::FieldAccess { span, .. } => span,
            Expr::StructLiteral { span, .. } => span,
            Expr::GcAlloc { span, .. } => span,
            Expr::If { span, .. } => span,
            Expr::Match { span, .. } => span,
            Expr::Some { span, .. } => span,
            Expr::None { span } => span,
            Expr::Unwrap { span, .. } => span,
            Expr::Block(block) => &block.span,
        }
    }
}
