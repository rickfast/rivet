use napi::bindgen_prelude::*;
use napi_derive::napi;
use std::sync::Arc;
use tokio::sync::Mutex;

#[napi]
pub struct RivetCompiler;

#[napi]
impl RivetCompiler {
    #[napi(constructor)]
    pub fn new() -> Self {
        Self
    }

    /// Compile Rivet source code to WASM
    #[napi]
    pub fn compile(&self, source: String) -> Result<Buffer> {
        rivetc::compile(&source)
            .map(|bytes| bytes.into())
            .map_err(|e| Error::from_reason(e.to_string()))
    }

    /// Parse Rivet source code and return diagnostics
    #[napi]
    pub fn check(&self, source: String) -> Result<Vec<Diagnostic>> {
        match rivetc::compile(&source) {
            Ok(_) => Ok(vec![]),
            Err(e) => {
                let msg = e.to_string();
                let (line, column) = extract_location(&msg);

                Ok(vec![Diagnostic {
                    line: line as u32,
                    column: column as u32,
                    message: msg,
                    severity: "error".to_string(),
                }])
            }
        }
    }
}

#[napi(object)]
pub struct Diagnostic {
    pub line: u32,
    pub column: u32,
    pub message: String,
    pub severity: String,
}

#[napi]
pub struct LanguageServer {
    inner: Arc<Mutex<Option<()>>>,
}

#[napi]
impl LanguageServer {
    #[napi(constructor)]
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(None)),
        }
    }

    /// Start the language server on stdio
    #[napi]
    pub async fn start(&self) -> Result<()> {
        rivet_lsp::run_server().await;
        Ok(())
    }

    /// Compile and check a document
    #[napi]
    pub async fn check_document(&self, source: String) -> Result<Vec<Diagnostic>> {
        let compiler = RivetCompiler::new();
        compiler.check(source)
    }
}

fn extract_location(message: &str) -> (usize, usize) {
    let line_re = message.find("line ");
    let col_re = message.find("column ");

    let line = if let Some(start) = line_re {
        let rest = &message[start + 5..];
        let end = rest
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest.len());
        rest[..end].parse().unwrap_or(1)
    } else {
        1
    };

    let column = if let Some(start) = col_re {
        let rest = &message[start + 7..];
        let end = rest
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest.len());
        rest[..end].parse().unwrap_or(1)
    } else {
        1
    };

    (line, column)
}
