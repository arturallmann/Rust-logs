use crate::parser::{Level, LogEntry, parse_line};
use serde::Serialize;
use std::collections::HashMap;

#[derive(Debug, Serialize)]
pub struct Summary {
    pub total: usize,
    pub errors: u32,
    pub warnings: u32,
    pub info: u32,
    pub debug: u32,
    pub entries: Vec<LogEntry>,
    pub bad_lines: Vec<BadLine>,
    pub top_errors: Vec<ErrorCount>,
}

#[derive(Debug, Serialize)]
pub struct BadLine {
    pub line_number: usize,
    pub reason: String,
}

#[derive(Debug, Serialize)]
pub struct ErrorCount {
    pub message: String,
    pub count: u32,
}

#[derive(Debug)]
struct ErrorStats {
    count: u32,
    first_line: usize,
}

pub fn analyze(contents: &str, top: usize) -> Summary {
    let mut error_counts: HashMap<String, ErrorStats> = HashMap::new();
    let mut summary = Summary {
        total: 0,
        errors: 0,
        warnings: 0,
        info: 0,
        debug: 0,
        entries: Vec::new(),
        bad_lines: Vec::new(),
        top_errors: Vec::new(),
    };
    for (index, line) in contents.lines().enumerate() {
        summary.total += 1;

        match parse_line(line, index + 1) {
            Ok(entry) => {
                match entry.level {
                    Level::Error => {
                        summary.errors += 1;
                        let message = entry.message.clone();
                        let stats = error_counts.entry(message).or_insert(ErrorStats {
                            count: 0,
                            first_line: index + 1,
                        });
                        stats.count += 1;
                    }
                    Level::Warn => summary.warnings += 1,
                    Level::Info => summary.info += 1,
                    Level::Debug => summary.debug += 1,
                }
                summary.entries.push(entry);
            }
            Err(error) => {
                summary.bad_lines.push(BadLine {
                    line_number: index + 1,
                    reason: error.to_string(),
                });
            }
        }
    }
    let mut sorted: Vec<(&String, &ErrorStats)> = error_counts.iter().collect();
    sorted.sort_by(|a, b| {
        b.1.count
            .cmp(&a.1.count)
            .then(a.1.first_line.cmp(&b.1.first_line))
    });
    for item in sorted.iter().take(top) {
        summary.top_errors.push(ErrorCount {
            message: item.0.clone(),
            count: item.1.count,
        });
    }
    summary
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_valid_line() {
        let contents = "2026-11-24 10:00:00 INFO Server started\n2026-11-24 10:00:00 DEBUG hello\n2026-11-24 11:00:00 ERROR Database connection failed\n\n";
        let summary = analyze(contents, 3);
        assert_eq!(summary.total, 4);
        assert_eq!(summary.errors, 1);
        assert_eq!(summary.info, 1);
    }
}
