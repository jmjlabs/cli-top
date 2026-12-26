#[cfg(not(target_arch = "wasm32"))]
use sysinfo::{ProcessesToUpdate, System};

#[cfg(feature = "wasm")]
pub mod wasm;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortBy {
    Cpu,
    Memory,
    Pid,
}

#[derive(Debug, Clone)]
pub struct ProcessSnapshot {
    pub pid: u32,
    pub name: String,
    pub cpu_percent: f32,
    pub memory_bytes: u64,
    pub status: String,
}

#[derive(Debug, Clone)]
pub struct SystemSnapshot {
    pub total_memory: u64,
    pub used_memory: u64,
    pub cpu_count: usize,
    pub global_cpu: f32,
    pub processes: Vec<ProcessSnapshot>,
}

#[cfg(not(target_arch = "wasm32"))]
pub fn capture_snapshot(sys: &mut System, sort_by: SortBy, limit: usize) -> SystemSnapshot {
    sys.refresh_cpu_all();
    sys.refresh_memory();
    sys.refresh_processes(ProcessesToUpdate::All, true);

    let mut procs: Vec<ProcessSnapshot> = sys
        .processes()
        .iter()
        .map(|(pid, p)| ProcessSnapshot {
            pid: pid.as_u32(),
            name: p.name().to_string_lossy().into_owned(),
            cpu_percent: p.cpu_usage(),
            memory_bytes: p.memory(),
            status: format!("{:?}", p.status()),
        })
        .collect();

    match sort_by {
        SortBy::Cpu => procs.sort_by(|a, b| b.cpu_percent.total_cmp(&a.cpu_percent)),
        SortBy::Memory => procs.sort_by(|a, b| b.memory_bytes.cmp(&a.memory_bytes)),
        SortBy::Pid => procs.sort_by(|a, b| a.pid.cmp(&b.pid)),
    }

    procs.truncate(limit);

    SystemSnapshot {
        total_memory: sys.total_memory(),
        used_memory: sys.used_memory(),
        cpu_count: sys.cpus().len(),
        global_cpu: sys.global_cpu_usage(),
        processes: procs,
    }
}

pub fn format_bytes_mib(bytes: u64) -> String {
    format!("{:.1} MiB", bytes as f64 / (1024.0 * 1024.0))
}

pub fn render_table(snap: &SystemSnapshot) -> String {
    let mut out = String::new();
    let mem_pct = if snap.total_memory > 0 {
        (snap.used_memory as f64 / snap.total_memory as f64) * 100.0
    } else {
        0.0
    };

    out.push_str(&format!(
        "cli-top | CPUs: {} ({:.1}%) | Mem: {} / {} ({:.1}%)\n",
        snap.cpu_count,
        snap.global_cpu,
        format_bytes_mib(snap.used_memory),
        format_bytes_mib(snap.total_memory),
        mem_pct
    ));
    out.push_str(&format!(
        "{:>8}  {:>7}  {:>11}  {:<10}  {}\n",
        "PID", "CPU%", "MEM", "STATE", "COMMAND"
    ));
    out.push_str(&"-".repeat(66));
    out.push('\n');

    for p in &snap.processes {
        out.push_str(&format!(
            "{:>8}  {:>6.1}%  {:>11}  {:<10}  {}\n",
            p.pid,
            p.cpu_percent,
            format_bytes_mib(p.memory_bytes),
            p.status,
            p.name
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn captures_and_renders_process_table() {
        let mut sys = System::new_all();
        let snap = capture_snapshot(&mut sys, SortBy::Memory, 5);
        assert!(snap.processes.len() <= 5);
        let rendered = render_table(&snap);
        assert!(rendered.contains("PID"));
        assert!(rendered.contains("COMMAND"));
    }
}
