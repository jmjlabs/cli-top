use wasm_bindgen::prelude::*;

use crate::{ProcessSnapshot, SortBy, SystemSnapshot, render_table};

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

/// Generates a simulated live process snapshot and renders it using `cli-top::render_table`.
#[wasm_bindgen]
pub fn render_simulated_top(sort_key: &str, limit: usize, tick: u32) -> String {
    let sort_by = match sort_key {
        "memory" => SortBy::Memory,
        "pid" => SortBy::Pid,
        _ => SortBy::Cpu,
    };

    let wave = |seed: u32, base: f32, amp: f32| -> f32 {
        let phase = ((tick.wrapping_mul(7) + seed.wrapping_mul(13)) % 20) as f32 / 20.0;
        let offset = (phase - 0.5).abs() * 2.0 * amp;
        ((base + offset) * 10.0).round() / 10.0
    };

    let mut procs = vec![
        ProcessSnapshot {
            pid: 1,
            name: "init".into(),
            cpu_percent: wave(1, 0.2, 0.6),
            memory_bytes: 14 * 1024 * 1024,
            status: "Sleep".into(),
        },
        ProcessSnapshot {
            pid: 142,
            name: "systemd-journal".into(),
            cpu_percent: wave(2, 0.8, 1.5),
            memory_bytes: 48 * 1024 * 1024,
            status: "Sleep".into(),
        },
        ProcessSnapshot {
            pid: 408,
            name: "nginx: worker".into(),
            cpu_percent: wave(3, 8.5, 12.0),
            memory_bytes: 128 * 1024 * 1024,
            status: "Run".into(),
        },
        ProcessSnapshot {
            pid: 731,
            name: "postgres".into(),
            cpu_percent: wave(4, 14.2, 18.0),
            memory_bytes: 612 * 1024 * 1024,
            status: "Run".into(),
        },
        ProcessSnapshot {
            pid: 1024,
            name: "rustc".into(),
            cpu_percent: wave(5, 42.0, 35.0),
            memory_bytes: 1420 * 1024 * 1024,
            status: "Run".into(),
        },
        ProcessSnapshot {
            pid: 1188,
            name: "redis-server".into(),
            cpu_percent: wave(6, 3.1, 4.0),
            memory_bytes: 256 * 1024 * 1024,
            status: "Sleep".into(),
        },
        ProcessSnapshot {
            pid: 1502,
            name: "node api".into(),
            cpu_percent: wave(7, 11.4, 9.5),
            memory_bytes: 384 * 1024 * 1024,
            status: "Run".into(),
        },
        ProcessSnapshot {
            pid: 2048,
            name: "cli-top (wasm)".into(),
            cpu_percent: wave(8, 1.2, 1.8),
            memory_bytes: 22 * 1024 * 1024,
            status: "Run".into(),
        },
    ];

    match sort_by {
        SortBy::Cpu => procs.sort_by(|a, b| b.cpu_percent.total_cmp(&a.cpu_percent)),
        SortBy::Memory => procs.sort_by(|a, b| b.memory_bytes.cmp(&a.memory_bytes)),
        SortBy::Pid => procs.sort_by(|a, b| a.pid.cmp(&b.pid)),
    }

    let total_cpu: f32 = procs.iter().map(|p| p.cpu_percent).sum();
    let used_mem: u64 = procs.iter().map(|p| p.memory_bytes).sum();
    let total_mem: u64 = 4 * 1024 * 1024 * 1024;
    procs.truncate(limit.clamp(1, procs.len()));

    let snap = SystemSnapshot {
        total_memory: total_mem,
        used_memory: used_mem,
        cpu_count: 4,
        global_cpu: (total_cpu / 4.0).min(100.0),
        processes: procs,
    };

    let table = render_table(&snap);
    format!(
        "{{\"cpu\":{:.1},\"used_mib\":{:.1},\"shown\":{},\"table\":\"{}\"}}",
        snap.global_cpu,
        snap.used_memory as f64 / (1024.0 * 1024.0),
        snap.processes.len(),
        escape_json(&table)
    )
}
