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

fn parse_level(text: &str) -> Option<Level> {
    match text {
        "INFO" => Some(Level::Info),
        "WARN" => Some(Level::Warn),
        "ERROR" => Some(Level::Error),
        _ => None,
    }
}

fn parse_line(line: &str) -> Option<LogEntry> {
    let mut parts = line.splitn(4, " "); // date, time, level, message
    let date = parts.next()?;
    let time = parts.next()?;
    let level = parts.next()?;
    let message = parts.next()?;
    let timestamp = format!("{date} {time}");

    Some(LogEntry {
        timestamp,
        level: parse_level(level)?,
        message: message.to_string(),
    })
}

fn main() {
    let contents = fs::read_to_string("sample.log").expect("could not read sample.log");

    let mut total = 0;
    let mut errors = 0;
    let mut warnings = 0;
    let mut info = 0;
    let mut skipped = 0;
    for line in contents.lines() {
        println!("{line}");
        total += 1;

        match parse_line(line) {
            Some(entry) => match entry.level {
                Level::Error => errors += 1,
                Level::Warn => warnings += 1,
                Level::Info => info += 1,
            },
            None => {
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
