use thiserror::Error;

#[derive(Debug, Error)]
pub enum SchemError {
    #[error("parse error: {0}")]
    Parse(String),

    #[error("validation error: {0}")]
    Validation(String),

    #[error("emit error: {0}")]
    Emit(String),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

/// A single human-readable diagnostic — used by the validator
/// so errors can be collected and printed together rather than
/// failing on the first one.
#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub level: DiagLevel,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum DiagLevel {
    Error,
    Warning,
}

impl std::fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let prefix = match self.level {
            DiagLevel::Error   => "error",
            DiagLevel::Warning => "warning",
        };
        write!(f, "{}: {}", prefix, self.message)
    }
}
