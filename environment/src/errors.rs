#[derive(Debug)]
pub enum AuditError {
    ParseError(String),
    LogicError(String),
}

impl std::fmt::Display for AuditError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AuditError::ParseError(msg) => write!(f, "Parse Error: {}", msg),
            AuditError::LogicError(msg) => write!(f, "Logic Error: {}", msg),
        }
    }
}