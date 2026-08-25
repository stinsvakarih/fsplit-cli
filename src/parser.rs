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

/// One input line together with the fields it produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub line: usize,
    pub fields: Vec<String>,
}

/// Split a single line, honouring quotes, doubled quotes and escapes.
pub fn split_record(line: &str, opts: &SplitOptions) -> Result<Vec<String>, SplitError> {
    let chars: Vec<char> = line.chars().collect();
    let mut fields = Vec::new();
    let mut buffer = String::new();
    let mut in_quotes = false;
    let mut index = 0;
    while index < chars.len() {
        let current = chars[index];
        if in_quotes {
            if Some(current) == opts.escape && index + 1 < chars.len() {
                buffer.push(chars[index + 1]);
                index += 2;
                continue;
            }
            if current == opts.quote {
                if index + 1 < chars.len() && chars[index + 1] == opts.quote {
                    buffer.push(opts.quote);
                    index += 2;
                    continue;
                }
                in_quotes = false;
                index += 1;
                continue;
            }
            buffer.push(current);
            index += 1;
            continue;
        }
        if current == opts.quote {
            if !buffer.is_empty() {
                return Err(SplitError::QuoteInsideField { field: fields.len() + 1 });
            }
            in_quotes = true;
            index += 1;
            continue;
        }
        if Some(current) == opts.escape && index + 1 < chars.len() {
            buffer.push(chars[index + 1]);
            index += 2;
            continue;
        }
        if current == opts.delimiter {
            fields.push(std::mem::take(&mut buffer));
            index += 1;
            continue;
        }
        buffer.push(current);
        index += 1;
    }
    if in_quotes {
        return Err(SplitError::UnterminatedQuote);
    }
    fields.push(buffer);
    Ok(fields)
}

/// Split every line of `text`, keeping the original line numbers.
pub fn split_records(
    text: &str,
    opts: &SplitOptions,
    skip_blank: bool,
) -> Result<Vec<Record>, SplitError> {
    opts.validate()?;
    let mut records = Vec::new();
    for (offset, raw) in text.lines().enumerate() {
        if skip_blank && raw.trim().is_empty() {
            continue;
        }
        records.push(Record { line: offset + 1, fields: split_record(raw, opts)? });
    }
    Ok(records)
}

/// Join fields for display, optionally prefixing the record line number.
pub fn format_record(fields: &[String], output_delim: char, number: Option<usize>) -> String {
    let mut line = String::new();
    if let Some(value) = number {
        line.push_str(&value.to_string());
        line.push(output_delim);
    }
    for (index, field) in fields.iter().enumerate() {
        if index > 0 {
            line.push(output_delim);
        }
        line.push_str(field);
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts() -> SplitOptions {
        SplitOptions::default()
    }

    #[test]
    fn splits_plain_record() {
        assert_eq!(split_record("a,b,c", &opts()).unwrap(), vec!["a", "b", "c"]);
    }

    #[test]
    fn keeps_delimiter_inside_quotes() {
        assert_eq!(split_record("\"a,b\",c", &opts()).unwrap(), vec!["a,b", "c"]);
    }

    #[test]
    fn doubles_quotes_inside_quoted_field() {
        let fields = split_record("\"say \"\"hi\"\"\",x", &opts()).unwrap();
        assert_eq!(fields, vec!["say \"hi\"", "x"]);
    }

    #[test]
    fn honours_backslash_escape() {
        assert_eq!(split_record("a\\,b,c", &opts()).unwrap(), vec!["a,b", "c"]);
        assert_eq!(split_record("\"a\\\"b\"", &opts()).unwrap(), vec!["a\"b"]);
    }

    #[test]
    fn trailing_delimiter_yields_empty_field() {
        assert_eq!(split_record("a,", &opts()).unwrap(), vec!["a", ""]);
    }

    #[test]
    fn rejects_unterminated_quote() {
        assert_eq!(split_record("\"open", &opts()), Err(SplitError::UnterminatedQuote));
    }

    #[test]
    fn rejects_quote_inside_unquoted_field() {
        assert_eq!(
            split_record("ab\"c", &opts()),
            Err(SplitError::QuoteInsideField { field: 1 })
        );
    }

    #[test]
    fn skip_blank_keeps_line_numbers() {
        let text = "a,b\n\nc,d\n";
        let records = split_records(text, &opts(), true).unwrap();
        assert_eq!(records.len(), 2);
        assert_eq!(records[1].line, 3);
        assert_eq!(records[1].fields, vec!["c", "d"]);
    }

    #[test]
    fn blank_line_is_one_empty_field() {
        let records = split_records("\n", &opts(), false).unwrap();
        assert_eq!(records[0].fields, vec![""]);
    }

    #[test]
    fn format_record_can_number_rows() {
        let fields = vec![String::from("a"), String::from("b")];
        assert_eq!(format_record(&fields, '\t', Some(7)), "7\ta\tb");
    }

    #[test]
    fn conflicting_settings_are_rejected() {
        let bad = SplitOptions::new(',', ',', None);
        assert_eq!(bad.validate(), Err(SplitError::ConflictingSyntax));
    }
}
