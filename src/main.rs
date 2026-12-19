use anyhow::{Context, Result};
use clap::Parser;
use rayon::prelude::*;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;

/// High-performance concurrent log analyzer & anomaly detector
#[derive(Parser, Debug)]
#[command(author, version, about)]
struct Args {
    /// Path to the log file to analyze
    #[arg(short, long)]
    file: PathBuf,

    /// Latency threshold (in ms) to flag as an anomaly
    #[arg(short, long, default_value_t = 500.0)]
    threshold: f64,
}

#[derive(Debug)]
struct LogEntry {
    level: String,
    endpoint: String,
    latency_ms: f64,
}

#[derive(Default, Debug)]
struct Metrics {
    total_lines: usize,
    malformed_lines: usize,
    level_counts: HashMap<String, usize>,
    anomalies: Vec<String>,
    total_latency: f64,
    valid_latency_count: usize,
}

impl Metrics {
    /// Merge metrics produced by different worker threads
    fn merge(mut self, other: Self) -> Self {
        self.total_lines += other.total_lines;
        self.malformed_lines += other.malformed_lines;
        self.total_latency += other.total_latency;
        self.valid_latency_count += other.valid_latency_count;
        self.anomalies.extend(other.anomalies);

        for (level, count) in other.level_counts {
            *self.level_counts.entry(level).or_insert(0) += count;
        }
        self
    }
}

/// Parses a structured log line formatted as: "LEVEL | /endpoint | 123.45ms"
fn parse_line(line: &str) -> Option<LogEntry> {
    let parts: Vec<&str> = line.split('|').map(|s| s.trim()).collect();
    if parts.len() != 3 {
        return None;
    }

    let latency_str = parts[2].strip_suffix("ms")?;
    let latency_ms = latency_str.parse::<f64>().ok()?;

    Some(LogEntry {
        level: parts[0].to_uppercase(),
        endpoint: parts[1].to_string(),
        latency_ms,
    })
}

fn main() -> Result<()> {
    let args = Args::parse();

    let file = File::open(&args.file)
        .with_context(|| format!("Failed to open log file: {:?}", args.file))?;
    let reader = BufReader::new(file);

    // Collect lines into memory for parallel chunk processing
    let lines: Vec<String> = reader
        .lines()
        .collect::<std::io::Result<_>>()
        .context("Error reading lines from file")?;

    // Map-Reduce across CPU threads using Rayon
    let summary = lines
        .par_iter()
        .fold(Metrics::default, |mut acc, line| {
            acc.total_lines += 1;
            match parse_line(line) {
                Some(entry) => {
                    *acc.level_counts.entry(entry.level.clone()).or_insert(0) += 1;
                    acc.total_latency += entry.latency_ms;
                    acc.valid_latency_count += 1;

                    if entry.latency_ms > args.threshold {
                        acc.anomalies.push(format!(
                            "[HIGH LATENCY] {} -> {:.2}ms",
                            entry.endpoint, entry.latency_ms
                        ));
                    }
                }
                None => acc.malformed_lines += 1,
            }
            acc
        })
        .reduce(Metrics::default, |a, b| a.merge(b));

    // Output Report
    println!("=== Log Sentinel Analysis Report ===");
    println!("Total Lines Processed : {}", summary.total_lines);
    println!("Malformed Lines       : {}", summary.malformed_lines);

    if summary.valid_latency_count > 0 {
        let avg_latency = summary.total_latency / summary.valid_latency_count as f64;
        println!("Average Latency       : {:.2} ms", avg_latency);
    }

    println!("\n--- Log Level Breakdown ---");
    for (level, count) in &summary.level_counts {
        println!("{:<10}: {}", level, count);
    }

    println!("\n--- Detected Anomalies (> {}ms) ---", args.threshold);
    if summary.anomalies.is_empty() {
        println!("None detected.");
    } else {
        for anomaly in &summary.anomalies {
            println!("{}", anomaly);
        }
    }

    Ok(())
}
