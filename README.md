# cli-top

A cross-platform terminal process and system resource monitor written in Rust. Displays live CPU utilization, memory consumption, and top processes sorted by CPU, memory, or PID with batch iteration mode (`-i`) for scripting.

---

## Architecture

```text
  OS Kernel (/proc, sysctl, Win32) --> [ sysinfo::System ]
                                               |
                                    refresh_cpu / memory / processes
                                               v
                                   [ capture_snapshot() ]
                                     Sort (Cpu | Memory | Pid) + Truncate(N)
                                               |
                                               v
                                   [ render_table() ] -> ANSI Frame (\x1B[2J\x1B[H) -> stdout
```

---

## Module Responsibilities

| File | Responsibility |
| --- | --- |
| `src/lib.rs` | `SystemSnapshot` / `ProcessSnapshot` data models, sorting, MiB formatting, and table renderer. |
| `src/main.rs` | `clap` CLI (`-d`, `-n`, `-i`, `-s`), ANSI refresh loop, and initial delta-CPU warmup. |
| `tests/cli.rs` | Batch-mode (`-i 1`) integration test verifying live process table output. |

---

## Design Decisions & Trade-Offs

- **Cross-Platform System Metrics (`sysinfo`):** Abstracts Linux `/proc`, macOS `sysctl`/Mach APIs, and Windows performance counters behind one safe Rust API.
- **200ms CPU Delta Warmup:** CPU usage is inherently a delta between two tick samples; waiting 200ms after initial `System::new_all()` ensures even single-iteration (`-i 1`) runs report meaningful `CPU%` instead of `0.0%`.
- **Pure ANSI Refresh Loop:** Uses standard `\x1B[2J\x1B[H` escape sequences instead of taking over raw terminal mode, keeping `-i 1` pipe-friendly for `grep` or logging.

---

## Complexity & Performance Profile

| Metric | Complexity / Value | Notes |
| --- | --- | --- |
| Refresh Cost | `O(P log P)` | `P` active OS processes sorted per refresh interval. |
| Memory Footprint | Low, reused `System` struct | Avoids reallocating process maps across ticks. |

---

## Usage & Testing

```bash
cargo build --release
./target/release/cli-top
./target/release/cli-top -s memory -n 15 -d 500
./target/release/cli-top -i 1 -n 10

make test && make lint
```

---

## Key Engineering Learnings

- **CPU Utilization Requires Two Samples:** Instantaneous `CPU%` does not exist; it is always computed as `(delta_proc_ticks / delta_total_ticks) * 100`.
- **Separating Data Capture from Rendering:** Returning a pure `SystemSnapshot` struct makes formatting and sorting unit-testable without terminal dependencies.
