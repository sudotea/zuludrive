use std::path::Path;
use std::time::Instant;

const CLOCK_TICKS_PER_SECOND: f64 = 100.0;
const BYTES_PER_KILOBYTE: u64 = 1024;

#[derive(Debug, Clone, Copy)]
pub struct CpuReading {
    cpu_seconds: f64,
    taken_at: Instant,
}

#[derive(Debug, Clone, Default)]
pub struct SystemMemory {
    pub total_bytes: Option<u64>,
    pub available_bytes: Option<u64>,
}

#[derive(Debug, Clone, Default)]
pub struct DiskSpace {
    pub total_bytes: Option<u64>,
    pub available_bytes: Option<u64>,
}

pub fn read_cpu() -> Option<CpuReading> {
    let stat = std::fs::read_to_string("/proc/self/stat").ok()?;
    let after_name = stat.rsplit_once(')')?.1;
    let fields: Vec<&str> = after_name.split_whitespace().collect();
    let user_ticks: f64 = fields.get(11)?.parse().ok()?;
    let system_ticks: f64 = fields.get(12)?.parse().ok()?;
    Some(CpuReading {
        cpu_seconds: (user_ticks + system_ticks) / CLOCK_TICKS_PER_SECOND,
        taken_at: Instant::now(),
    })
}

pub fn cpu_percent_between(earlier: CpuReading, later: CpuReading) -> Option<f64> {
    let wall_seconds = later.taken_at.duration_since(earlier.taken_at).as_secs_f64();
    if wall_seconds <= 0.0 {
        return None;
    }
    let cores = std::thread::available_parallelism().map_or(1, |count| count.get()) as f64;
    Some(((later.cpu_seconds - earlier.cpu_seconds) / wall_seconds / cores * 100.0).clamp(0.0, 100.0))
}

fn kilobyte_field(contents: &str, field_name: &str) -> Option<u64> {
    contents
        .lines()
        .find(|line| line.starts_with(field_name))?
        .split_whitespace()
        .nth(1)?
        .parse::<u64>()
        .ok()
        .map(|kilobytes| kilobytes * BYTES_PER_KILOBYTE)
}

pub fn process_thread_count() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    status
        .lines()
        .find(|line| line.starts_with("Threads:"))?
        .split_whitespace()
        .nth(1)?
        .parse()
        .ok()
}

pub fn process_memory_bytes() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    kilobyte_field(&status, "VmRSS:")
}

pub fn system_memory() -> SystemMemory {
    let Ok(meminfo) = std::fs::read_to_string("/proc/meminfo") else {
        return SystemMemory::default();
    };
    SystemMemory {
        total_bytes: kilobyte_field(&meminfo, "MemTotal:"),
        available_bytes: kilobyte_field(&meminfo, "MemAvailable:"),
    }
}

pub fn load_average() -> Option<[f64; 3]> {
    let contents = std::fs::read_to_string("/proc/loadavg").ok()?;
    let mut values = contents.split_whitespace().map(|value| value.parse::<f64>().ok());
    Some([values.next()??, values.next()??, values.next()??])
}

#[cfg(unix)]
pub fn disk_space(path: &Path) -> DiskSpace {
    match nix::sys::statvfs::statvfs(path) {
        Ok(stats) => {
            let fragment_size = stats.fragment_size() as u64;
            DiskSpace {
                total_bytes: Some(stats.blocks() as u64 * fragment_size),
                available_bytes: Some(stats.blocks_available() as u64 * fragment_size),
            }
        }
        Err(_) => DiskSpace::default(),
    }
}

#[cfg(not(unix))]
pub fn disk_space(_path: &Path) -> DiskSpace {
    DiskSpace::default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_kilobyte_fields() {
        let sample = "Name:\tzuludrive\nVmRSS:\t   2048 kB\n";
        assert_eq!(kilobyte_field(sample, "VmRSS:"), Some(2048 * 1024));
        assert_eq!(kilobyte_field(sample, "VmSwap:"), None);
    }
}
