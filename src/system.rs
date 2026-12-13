use crate::utils::read_path;

pub struct SystemInfo {
    pub unix_name: String,
    pub model: String,
    pub firmware: String,
    pub kernel: String,
    pub architecture: String,
    pub uptime: String,
}

pub fn collect() -> SystemInfo {
    SystemInfo {
        unix_name: read_unix_name(),
        model: read_model(),
        firmware: read_firmware(),
        kernel: read_kernel(),
        architecture: std::env::consts::ARCH.to_string(),
        uptime: read_uptime_str(),
    }
}

fn read_unix_name() -> String {
    let username = read_username();
    let hostname = read_hostname();
    format!("{username}@{hostname}")
}

fn read_hostname() -> String {
    whoami::hostname().unwrap_or_else(|_| "Unknown".to_string())
}

fn read_username() -> String {
    whoami::username().unwrap_or_else(|_| "Unknown".to_string())
}

fn read_model() -> String {
    let model = read_path("/tmp/sysinfo/model");
    model.trim().to_owned()
}

fn read_firmware() -> String {
    let firmware = read_path("/etc/openwrt_release");
    let description = firmware
        .lines()
        .find_map(|line| {
            let value = line.strip_prefix("DISTRIB_DESCRIPTION=")?;
            let cleaned = value.trim_matches('\'');
            Some(cleaned)
        })
        .unwrap_or("Unknown");
    description.trim().to_owned()
}

fn read_kernel() -> String {
    let kernel_release = read_path("/proc/sys/kernel/osrelease");
    let kernel_type = read_path("/proc/sys/kernel/ostype");
    format!("{} {}", kernel_type.trim(), kernel_release.trim())
}

fn read_uptime_str() -> String {
    let uptime = read_path("/proc/uptime");
    uptime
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
        .unwrap_or_else(|| "Unknown".to_string())
}
