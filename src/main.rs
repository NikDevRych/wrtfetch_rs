fn main() {
    let hostname = whoami::hostname().unwrap_or_else(|_| "Unknown".to_string());
    let username = whoami::username().unwrap_or_else(|_| "Unknown".to_string());

    let unix_name = format!("{username}@{hostname}");
    let bar = "-".repeat(unix_name.len());

    let model = read_path("/tmp/sysinfo/model");
    let firmware = read_path("/etc/openwrt_release");
    let description = firmware
        .lines()
        .find_map(|line| {
            let value = line.strip_prefix("DISTRIB_DESCRIPTION=")?;
            let cleaned = value.trim_matches('\'');
            Some(cleaned)
        })
        .unwrap_or("Unknown");

    let kernel_release = read_path("/proc/sys/kernel/osrelease");
    let kernel_type = read_path("/proc/sys/kernel/ostype");
    let kernel = format!("{} {}", kernel_type.trim(), kernel_release.trim());

    let arch = std::env::consts::ARCH;
    let uptime = read_path("/proc/uptime");
    let uptime_str = uptime
        .split_whitespace()
        .next()
        .and_then(|val| {
            let f_val = val.parse::<f64>().ok()?;
            let u_val = f_val as u64;
            Some(u_val)
        })
        .map(|val| {
            let days = val / 86_400;
            let rem = val % 86_400;
            let hours = rem / 3_600;
            let minutes = (rem % 3_600) / 60;
            let seconds = rem % 60;
            (days, hours, minutes, seconds)
        })
        .map(|(days, hours, minutes, seconds)| {
            format!("{days} days, {hours} hours, {minutes} minutes, {seconds} seconds")
        })
        .unwrap_or("Unknown".to_string());

    let mem_info = read_path("/proc/meminfo");
    let mem_total = read_memory(&mem_info, "MemTotal:");
    let mem_available = read_memory(&mem_info, "MemAvailable:");
    let mem_used = mem_total.saturating_sub(mem_available);

    println!("{unix_name}");
    println!("{bar}");
    println!("{:<12} {}", "Model:", model.trim());
    println!("{:<12} {}", "Firmware:", description.trim());
    println!("{:<12} {}", "Kernel:", kernel);
    println!("{:<12} {}", "Architecture:", arch);
    println!("{:<12} {}", "Uptime:", uptime_str);
    println!(
        "{:<12} {} MiB / {} MiB",
        "Memory:",
        mem_used / 1024,
        mem_total / 1024
    );
}

fn read_path(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|_| "Unknown".to_string())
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
