use clap::ValueEnum;
use serde::Serialize;
#[derive(Debug, Clone, Copy, PartialEq, ValueEnum, Serialize)]
pub enum Level {
    Info,
    Warn,
    Error,
    Debug,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct LogEntry {
    pub line_number: usize,
    pub timestamp: String,
    pub level: Level,
    pub message: String,
}

#[derive(Debug, PartialEq)]
pub enum ParseError {
    MissingField,
    UnknownLevel(String),
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            ParseError::MissingField => write!(f, "missing field"),
            ParseError::UnknownLevel(level) => write!(f, "unknown log level \"{level}\""),
        }
    }
}

fn parse_level(text: &str) -> Result<Level, ParseError> {
    match text {
        "INFO" => Ok(Level::Info),
        "WARN" => Ok(Level::Warn),
        "ERROR" => Ok(Level::Error),
        "DEBUG" => Ok(Level::Debug),
        _ => Err(ParseError::UnknownLevel(text.to_string())),
    }
}

pub fn parse_line(line: &str, line_number: usize) -> Result<LogEntry, ParseError> {
    let mut parts = line.splitn(4, " "); // date, time, level, message
    let date = parts.next().ok_or(ParseError::MissingField)?;
    let time = parts.next().ok_or(ParseError::MissingField)?;
    let level = parts.next().ok_or(ParseError::MissingField)?;
    let message = parts.next().ok_or(ParseError::MissingField)?;
    let timestamp = format!("{date} {time}");

    Ok(LogEntry {
        line_number,
        timestamp,
        level: parse_level(
            &level
                .trim_matches(['[', ']', '{', '}', '(', ')'])
                .to_uppercase(),
        )?,
        message: message.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_valid_line() {
        let entry = parse_line("2026-11-24 10:00:00 INFO Server started", 1).unwrap();
        assert_eq!(entry.timestamp, "2026-11-24 10:00:00");
        assert_eq!(entry.level, Level::Info);
        assert_eq!(entry.message, "Server started");
    }

    #[test]
    fn message_keeps_spaces() {
        let entry = parse_line("2026-11-24 11:00:00 ERROR Database connection failed", 2).unwrap();
        assert_eq!(entry.message, "Database connection failed");
    }

    #[test]
    fn can_read_lowercase() {
        let entry = parse_line("2026-11-24 11:00:00 error Database connection failed", 2).unwrap();
        assert_eq!(entry.level, Level::Error);
    }

    #[test]
    fn can_read_debug() {
        let entry = parse_line("2026-11-24 11:00:00 DEBUG Database connection failed", 2).unwrap();
        assert_eq!(entry.level, Level::Debug);
    }

    #[test]
    fn can_read_braces() {
        let entry =
            parse_line("2026-11-24 11:00:00 [ERROR] Database connection failed", 2).unwrap();
        assert_eq!(entry.level, Level::Error);
    }

    #[test]
    fn unknown_level() {
        assert_eq!(
            parse_line("2026-11-24 10:00:00 TRACE hello", 3),
            Err(ParseError::UnknownLevel("TRACE".to_string()))
        );
    }

    #[test]
    fn missing_field() {
        assert_eq!(parse_line("", 4), Err(ParseError::MissingField))
    }
}
