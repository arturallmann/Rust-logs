mod parser;
use clap::Parser;
use parser::{Level, parse_line};
use std::collections::HashMap;
use std::fs;

#[derive(Debug)]
struct ErrorStats {
    count: u32,
    first_line: usize,
}

/// Analyze a log file and summarise its errors
#[derive(Parser)]
#[command(version, about)]
struct Args {
    /// Path to the log file
    file: String,

    /// Only print entries with this level
    #[arg(short, long)]
    level: Option<Level>,

    /// How many of the most common errors to show
    #[arg(short, long, default_value_t = 3)]
    top: usize,
}

fn main() {
    let args = Args::parse();
    let path = &args.file;
    let contents = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("Could not read logs {path}: {error}");
            std::process::exit(1);
        }
    };

    let mut total = 0;
    let mut errors = 0;
    let mut warnings = 0;
    let mut info = 0;
    let mut skipped = 0;
    let mut error_counts: HashMap<String, ErrorStats> = HashMap::new();

    for (index, line) in contents.lines().enumerate() {
        total += 1;

        match parse_line(line) {
            Ok(entry) => {
                let show = match args.level {
                    Some(level) => level == entry.level,
                    None => true,
                };
                if show {
                    println!("{} {:?} {}", entry.timestamp, entry.level, entry.message);
                }
                match entry.level {
                    Level::Error => {
                        errors += 1;
                        let stats = error_counts.entry(entry.message).or_insert(ErrorStats {
                            count: 0,
                            first_line: index + 1,
                        });
                        stats.count += 1;
                    }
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

    let mut sorted: Vec<(&String, &ErrorStats)> = error_counts.iter().collect();
    sorted.sort_by(|a, b| {
        b.1.count
            .cmp(&a.1.count)
            .then(a.1.first_line.cmp(&b.1.first_line))
    });

    println!("Total lines: {total}");
    println!("Errors: {errors}");
    println!("Warnings: {warnings}");
    println!("Info: {info}");
    println!("Skipped: {skipped}");
    println!("Most common errors:");
    for item in sorted.iter().take(args.top) {
        println!("{}x {}", item.1.count, item.0);
    }
}
