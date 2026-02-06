use std::fmt;

#[derive(Debug, Clone)]
pub struct Span {
    pub line: usize,
    pub column: usize,
    pub length: usize,
}

impl Span {
    pub fn new(line: usize, column: usize, length: usize) -> Self {
        Self { line, column, length }
    }
}

#[derive(Debug)]
pub enum Error {
    Parse { message: String, span: Option<Span> },
    Type { message: String, span: Option<Span> },
    Codegen { message: String },
    Internal { message: String },
}

impl Error {
    pub fn parse(message: impl Into<String>) -> Self {
        Self::Parse { message: message.into(), span: None }
    }

    pub fn parse_at(message: impl Into<String>, span: Span) -> Self {
        Self::Parse { message: message.into(), span: Some(span) }
    }

    pub fn type_error(message: impl Into<String>) -> Self {
        Self::Type { message: message.into(), span: None }
    }

    pub fn type_error_at(message: impl Into<String>, span: Span) -> Self {
        Self::Type { message: message.into(), span: Some(span) }
    }

    pub fn codegen(message: impl Into<String>) -> Self {
        Self::Codegen { message: message.into() }
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::Internal { message: message.into() }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Parse { message, span } => {
                if let Some(span) = span {
                    write!(f, "Parse error at line {}, column {}: {}",
                           span.line, span.column, message)
                } else {
                    write!(f, "Parse error: {}", message)
                }
            }
            Error::Type { message, span } => {
                if let Some(span) = span {
                    write!(f, "Type error at line {}, column {}: {}",
                           span.line, span.column, message)
                } else {
                    write!(f, "Type error: {}", message)
                }
            }
            Error::Codegen { message } => write!(f, "Code generation error: {}", message),
            Error::Internal { message } => write!(f, "Internal compiler error: {}", message),
        }
    }
}

impl std::error::Error for Error {}
