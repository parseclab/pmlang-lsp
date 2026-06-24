// diagnostics.rs
use tower_lsp_server::ls_types::*;

pub struct PMLDiagnostic {
    pub message: String,
    pub range: Range,
    pub severity: DiagnosticSeverity,
}

/// Пока заглушка — потом сюда подключим pmlang-grammar
pub fn check(_source: &str) -> Vec<Diagnostic> {
    // TODO: подключить pest парсер
    // match PMLangParser::parse(Rule::program, source) {
    //     Ok(_) => vec![],
    //     Err(e) => vec![pest_error_to_diagnostic(e)],
    // }
    todo![]
}

// Конвертирует pest::error::Error в LSP Diagnostic
// Раскомментировать когда подключим грамматику
// fn pest_error_to_diagnostic(e: pest::error::Error<Rule>) -> Diagnostic {
//     use pest::error::LineColLocation;
//     let (line, col) = match e.line_col {
//         LineColLocation::Pos((l, c)) => (l as u32 - 1, c as u32 - 1),
//         LineColLocation::Span((l, c), _) => (l as u32 - 1, c as u32 - 1),
//     };
//     Diagnostic {
//         range: Range {
//             start: Position { line, character: col },
//             end:   Position { line, character: col + 1 },
//         },
//         severity: Some(DiagnosticSeverity::ERROR),
//         message: e.to_string(),
//         source: Some("pmlang".to_string()),
//         ..Default::default()
//     }
// }
