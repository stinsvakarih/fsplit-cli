//! Quote-aware splitting of delimited records.

use std::fmt;

/// Characters that control how a record is cut into fields.
#[derive(Debug, Clone, Copy)]
pub struct SplitOptions {
    pub delimiter: char,
    pub quote: char,
    pub escape: Option<char>,
}

impl Default for SplitOptions {
    fn default() -> Self {
        SplitOptions { delimiter: ',', quote: '"', escape: Some('\\') }
    }
}

impl SplitOptions {
    /// Build a set of options explicitly; `None` disables escaping.
    pub fn new(delimiter: char, quote: char, escape: Option<char>) -> Self {
        SplitOptions { delimiter, quote, escape }
    }

    /// Reject combinations that cannot be interpreted consistently.
    pub fn validate(&self) -> Result<(), SplitError> {
        if self.delimiter == self.quote {
            return Err(SplitError::ConflictingSyntax);
        }
        if self.escape == Some(self.delimiter) || self.escape == Some(self.quote) {
            return Err(SplitError::ConflictingSyntax);
        }
        Ok(())
    }
}

/// Reasons a record cannot be split.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplitError {
    ConflictingSyntax,
    QuoteInsideField { field: usize },
    UnterminatedQuote,
}

impl fmt::Display for SplitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SplitError::ConflictingSyntax => write!(f, "delimiter, quote and escape settings overlap"),
            SplitError::QuoteInsideField { field } => {
                write!(f, "quote character inside unquoted field {field}")
            }
            SplitError::UnterminatedQuote => write!(f, "quoted field is never closed"),
        }
    }
}
