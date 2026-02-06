use tower_lsp::lsp_types::*;

pub fn check_document(text: &str) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();

    // Try to compile the document
    match rivetc::compile(text) {
        Ok(_) => {
            // Compilation successful, no errors
        }
        Err(err) => {
            // Parse error message to extract location info
            let message = err.to_string();

            // Extract line and column if available
            let (line, column) = extract_location(&message);

            let diagnostic = Diagnostic {
                range: Range {
                    start: Position {
                        line: line.saturating_sub(1) as u32,
                        character: column.saturating_sub(1) as u32,
                    },
                    end: Position {
                        line: line.saturating_sub(1) as u32,
                        character: (column + 20).min(100) as u32,
                    },
                },
                severity: Some(DiagnosticSeverity::ERROR),
                code: None,
                source: Some("rivet".to_string()),
                message,
                related_information: None,
                tags: None,
                code_description: None,
                data: None,
            };

            diagnostics.push(diagnostic);
        }
    }

    diagnostics
}

fn extract_location(message: &str) -> (usize, usize) {
    // Parse "line X, column Y" from error messages
    let line_re = message.find("line ");
    let col_re = message.find("column ");

    let line = if let Some(start) = line_re {
        let rest = &message[start + 5..];
        let end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
        rest[..end].parse().unwrap_or(1)
    } else {
        1
    };

    let column = if let Some(start) = col_re {
        let rest = &message[start + 7..];
        let end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
        rest[..end].parse().unwrap_or(1)
    } else {
        1
    };

    (line, column)
}
