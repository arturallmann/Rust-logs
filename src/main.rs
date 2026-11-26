use std::fs;

#[derive(Debug)]
enum Level {
    Info,
    Warn,
    Error,
}

#[derive(Debug)]
struct LogEntry {
    timestamp: String,
    level: Level,
    message: String,
}

#[derive(Debug)]
enum ParseError {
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
        _ => Err(ParseError::UnknownLevel(text.to_string())),
    }
}

fn parse_line(line: &str) -> Result<LogEntry, ParseError> {
    let mut parts = line.splitn(4, " "); // date, time, level, message
    let date = parts.next().ok_or(ParseError::MissingField)?;
    let time = parts.next().ok_or(ParseError::MissingField)?;
    let level = parts.next().ok_or(ParseError::MissingField)?;
    let message = parts.next().ok_or(ParseError::MissingField)?;
    let timestamp = format!("{date} {time}");

    Ok(LogEntry {
        timestamp,
        level: parse_level(level)?,
        message: message.to_string(),
    })
}

fn main() {
    let contents = match fs::read_to_string("sample.log") {
        Ok(text) => text,
        Err(error) => {
            eprintln!("Could not read logs: {error}");
            std::process::exit(1);
        }
    };

    let mut total = 0;
    let mut errors = 0;
    let mut warnings = 0;
    let mut info = 0;
    let mut skipped = 0;

    for (index, line) in contents.lines().enumerate() {
        total += 1;

        match parse_line(line) {
            Ok(entry) => {
                println!("{} {:?} {}", entry.timestamp, entry.level, entry.message);
                match entry.level {
                    Level::Error => errors += 1,
                    Level::Warn => warnings += 1,
                    Level::Info => info += 1,
                }
            }
            Err(error) => {
                let line_number = index + 1;
                eprintln!("Line {line_number}: {error}");
                skipped += 1;
            }
        }
    }

    println!("Total lines: {total}");
    println!("Errors: {errors}");
    println!("Warnings: {warnings}");
    println!("Info: {info}");
    println!("Skipped: {skipped}");
}
