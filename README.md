# Gotham Sentinel

## "Hey yourself! I'm just having fun with Rust"
------------------------------------------------------
 Rust has High-level features and at the same time gives us Low-level control

-------------------------------------------------------
Gotham Sentinel: 

A multi-threaded command-line log analyzer and latency anomaly detector written in Rust. Intended to process structured application logs concurrently, surface latency bottlenecks, and aggregate operational metrics with minimal memory overhead.

## Features

* **Data-Parallel Processing:** Uses `Rayon` to partition log files across available CPU cores via a lock-free map-reduce pipeline.
* **Resilient Parsing:** Safely handles corrupted or malformed log entries without panicking, tracking parse failures alongside valid metrics.
* **Configurable Anomaly Detection:** Flags endpoints exceeding custom response-time thresholds and computes overall average latency.
* **Structured CLI:** Powered by `clap` for clean flag parsing, default values, and built-in `--help` documentation.

## Expected Log Format

Log Sentinel expects pipe-delimited entries structured as `LEVEL | /endpoint | latency`:

```text
INFO | /api/v1/auth | 45.2ms
WARN | /api/v1/inference | 310.5ms
ERROR | /api/v1/inference | 890.1ms
CRITICAL | /api/v1/db-sync | 1240.8ms
```

## Getting Started

### Prerequisites

* Rust toolchain (`rustc` and `cargo` 1.70+)

### Installation & Build

Clone the repository and compile the optimized release binary:

```bash
git clone https://github.com
cd log-sentinel
cargo build --release
```

### Usage

Run the binary against a log file using `--file` (or `-f`) and an optional latency `--threshold` (or `-t`) in milliseconds (defaults to `500.0`):

```bash
cargo run --release -- --file sample.log --threshold 500
```

#### Example Output

```text
=== Log Sentinel Analysis Report ===
Total Lines Processed : 6
Malformed Lines       : 1
Average Latency       : 499.72 ms

--- Log Level Breakdown ---
INFO      : 2
WARN      : 1
ERROR     : 1
CRITICAL  : 1

--- Detected Anomalies (> 500ms) ---
[HIGH LATENCY] /api/v1/inference -> 890.10ms
[HIGH LATENCY] /api/v1/db-sync -> 1240.80ms
```

## Architecture Overview

1. **Ingestion:** Reads log lines from disk via a buffered reader (`BufReader`).
2. **Parallel Fold:** Distributes line parsing across worker threads using `par_iter().fold()`, building thread-local `Metrics` accumulators without mutex contention.
3. **Reduction:** Merges thread-local structs into a single summary report via `.reduce()`.

## License

MIT
