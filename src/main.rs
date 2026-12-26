use std::io::{self, Write};
use std::process::ExitCode;
use std::thread;
use std::time::Duration;

use clap::{Parser, ValueEnum};
use cli_top::{SortBy, capture_snapshot, render_table};
use sysinfo::System;

#[derive(Copy, Clone, Debug, ValueEnum)]
enum SortArg {
    Cpu,
    Memory,
    Pid,
}

impl From<SortArg> for SortBy {
    fn from(s: SortArg) -> Self {
        match s {
            SortArg::Cpu => SortBy::Cpu,
            SortArg::Memory => SortBy::Memory,
            SortArg::Pid => SortBy::Pid,
        }
    }
}

#[derive(Parser, Debug)]
#[command(
    name = "cli-top",
    version,
    about = "Real-time terminal process and resource monitor"
)]
struct Cli {
    /// Refresh interval in milliseconds
    #[arg(short = 'd', long = "delay-ms", default_value_t = 1000)]
    delay_ms: u64,

    /// Maximum number of processes to display
    #[arg(short = 'n', long = "limit", default_value_t = 20)]
    limit: usize,

    /// Number of iterations before exiting (0 = run continuously)
    #[arg(short = 'i', long = "iterations", default_value_t = 0)]
    iterations: u64,

    /// Sort processes by cpu, memory, or pid
    #[arg(short = 's', long = "sort", value_enum, default_value_t = SortArg::Cpu)]
    sort: SortArg,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let mut sys = System::new_all();
    // Initial short sleep allows delta CPU percentages to be calculated accurately.
    thread::sleep(Duration::from_millis(200));

    let mut count = 0u64;
    let stdout = io::stdout();

    loop {
        let snap = capture_snapshot(&mut sys, cli.sort.into(), cli.limit);
        let frame = render_table(&snap);

        let mut handle = stdout.lock();
        if cli.iterations != 1 {
            // ANSI clear screen + cursor home for flicker-free terminal updates.
            let _ = write!(handle, "\x1B[2J\x1B[H");
        }
        let _ = write!(handle, "{frame}");
        let _ = handle.flush();

        count += 1;
        if cli.iterations > 0 && count >= cli.iterations {
            break;
        }
        thread::sleep(Duration::from_millis(cli.delay_ms.max(100)));
    }

    ExitCode::SUCCESS
}
