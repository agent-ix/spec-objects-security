/// Why no rule was generated, or a rule file not read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ErrorCode {
    /// The input is no `quire.flow-report/v1`, or lacks what the rule needs.
    Report,
    /// The rule does not occur exactly once in the report.
    Rule,
    /// The name of the rule cannot name a clause.
    RuleName,
    /// The rule has another subject than `data_sink` alone.
    Subject,
    /// A condition has no place in the mapping table.
    Condition,
    /// The report states other values for a field than a sink event or the rule.
    Vocabulary,
    /// Two documents of one type have the same id.
    RepeatedId,
    /// A text has a character or length that is not allowed in a rule file.
    UnsafeText,
    /// A document lacks a value that the rule needs, or has a wrong one.
    Document,
    /// A `watches` line of a rule file does not have its form.
    Watches,
}

/// Why no rule was generated or read, and for which value, document or line.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{message}")]
pub struct Error {
    code: ErrorCode,
    message: String,
}

impl Error {
    pub(crate) fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    /// The kind of the cause.
    #[must_use]
    pub const fn code(&self) -> ErrorCode {
        self.code
    }
}
