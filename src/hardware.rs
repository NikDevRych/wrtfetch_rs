use crate::utils::read_path;

pub struct HardwareInfo {
    pub memory: String,
}

pub fn collect() -> HardwareInfo {
    HardwareInfo {
        memory: read_memory_info(),
    }
}

fn read_memory_info() -> String {
    let mem_info = read_path("/proc/meminfo");
    let mem_total = read_memory(&mem_info, "MemTotal:");
    let mem_available = read_memory(&mem_info, "MemAvailable:");
    let mem_used = mem_total.saturating_sub(mem_available);
    format!("{} MiB / {} MiB", mem_used / 1024, mem_total / 1024)
}

fn read_memory(content: &str, info_name: &str) -> u32 {
    content
        .lines()
        .find_map(|val| {
            let mem_str = val.strip_prefix(info_name)?;
            let mem_str = mem_str.split_ascii_whitespace().next()?;
            let u_mem = mem_str.parse::<u32>().ok()?;
            Some(u_mem)
        })
        .unwrap_or(0)
}
