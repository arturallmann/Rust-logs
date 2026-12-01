use clap::Parser;
use log_analyzer::analysis::analyze;
use log_analyzer::parser::Level;
use std::fs;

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

    /// Print the summary as JSON
    #[arg(long)]
    json: bool,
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
    let mut summary = analyze(&contents, args.top);

    if let Some(level) = args.level {
        summary.entries.retain(|entry| entry.level == level);
    }
    if args.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&summary).expect("summary is valid JSON")
        );
    } else {
        println!("Total lines: {}", summary.total);
        println!("Errors: {}", summary.errors);
        println!("Warnings: {}", summary.warnings);
        println!("Info: {}", summary.info);
        println!("Debug: {}", summary.debug);
        println!("Skipped: {}", summary.bad_lines.len());
        for entry in summary.entries {
            println!("{} {:?} {}", entry.timestamp, entry.level, entry.message);
        }

        for bad_line in summary.bad_lines {
            eprintln!("Line {}: {}", bad_line.line_number, bad_line.reason);
        }
        println!("Top {} most common errors:", args.top);
        for top_error in summary.top_errors {
            println!("{}x {}", top_error.count, top_error.message);
        }
    }
}
