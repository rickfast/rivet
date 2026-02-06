use crate::error::Span;

#[derive(Debug, Clone)]
pub struct Module {
    pub items: Vec<Item>,
}

#[derive(Debug, Clone)]
pub enum Item {
    Struct(Struct),
    Function(Function),
    ImportBlock(ImportBlock),
}

#[derive(Debug, Clone)]
pub struct Struct {
    pub name: String,
    pub fields: Vec<Field>,
    pub span: Option<Span>,
}

#[derive(Debug, Clone)]
pub struct Field {
    pub name: String,
    pub ty: Type,
    pub mutable: bool,
    pub span: Option<Span>,
}

#[derive(Debug, Clone)]
pub struct Function {
    pub name: String,
    pub params: Vec<Param>,
    pub return_type: Type,
    pub body: Option<Block>,
    pub is_export: bool,
    pub span: Option<Span>,
}

#[derive(Debug, Clone)]
pub struct Param {
    pub name: String,
    pub ty: Type,
    pub span: Option<Span>,
}

#[derive(Debug, Clone)]
pub struct ImportBlock {
    pub module: String,
    pub functions: Vec<ImportFunction>,
    pub span: Option<Span>,
}

#[derive(Debug, Clone)]
pub struct ImportFunction {
    pub name: String,
    pub params: Vec<Param>,
    pub return_type: Type,
    pub span: Option<Span>,
}

#[derive(Debug, Clone)]
pub struct Block {
    pub statements: Vec<Statement>,
    pub span: Option<Span>,
}

#[derive(Debug, Clone)]
pub enum Statement {
    Let {
        name: String,
        ty: Option<Type>,
        value: Expr,
        span: Option<Span>,
    },
    Return {
        value: Option<Expr>,
        span: Option<Span>,
    },
    Expr(Expr),
}

#[derive(Debug, Clone)]
pub enum Expr {
    IntLiteral {
        value: i64,
        span: Option<Span>,
    },
    FloatLiteral {
        value: f64,
        span: Option<Span>,
    },
    BoolLiteral {
        value: bool,
        span: Option<Span>,
    },
    Identifier {
        name: String,
        span: Option<Span>,
    },
    Binary {
        op: BinaryOp,
        left: Box<Expr>,
        right: Box<Expr>,
        span: Option<Span>,
    },
    Unary {
        op: UnaryOp,
        operand: Box<Expr>,
        span: Option<Span>,
    },
    Call {
        function: String,
        args: Vec<Expr>,
        span: Option<Span>,
    },
    FieldAccess {
        object: Box<Expr>,
        field: String,
        span: Option<Span>,
    },
    StructLiteral {
        name: String,
        fields: Vec<(String, Expr)>,
        span: Option<Span>,
    },
    GcAlloc {
        inner: Box<Expr>,
        span: Option<Span>,
    },
    If {
        condition: Box<Expr>,
        then_block: Block,
        else_block: Option<Block>,
        span: Option<Span>,
    },
    Match {
        scrutinee: Box<Expr>,
        arms: Vec<MatchArm>,
        span: Option<Span>,
    },
    Some {
        value: Box<Expr>,
        span: Option<Span>,
    },
    None {
        span: Option<Span>,
    },
    Unwrap {
        value: Box<Expr>,
        span: Option<Span>,
    },
    Block(Block),
}

#[derive(Debug, Clone)]
pub struct MatchArm {
    pub pattern: Pattern,
    pub body: Expr,
    pub span: Option<Span>,
}

#[derive(Debug, Clone)]
pub enum Pattern {
    Some { name: String, span: Option<Span> },
    None { span: Option<Span> },
    Wildcard { span: Option<Span> },
}

#[derive(Debug, Clone, PartialEq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
}

#[derive(Debug, Clone)]
pub enum UnaryOp {
    Neg,
    Not,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    I32,
    I64,
    F32,
    F64,
    Bool,
    Unit,
    Ref(String),
    Opt(Box<Type>),
    Named(String),
}

impl Type {
    pub fn is_numeric(&self) -> bool {
        matches!(self, Type::I32 | Type::I64 | Type::F32 | Type::F64)
    }

    pub fn is_int(&self) -> bool {
        matches!(self, Type::I32 | Type::I64)
    }

    pub fn is_float(&self) -> bool {
        matches!(self, Type::F32 | Type::F64)
    }
}
