#[derive(Debug, Clone)]
pub enum ExportSeverity {
    Warning,
    Error,
}

#[derive(Debug, Clone)]
pub struct ExportValidationIssue {
    pub severity: ExportSeverity,
    pub message: String,
}