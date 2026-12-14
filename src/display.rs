use crate::{hardware::HardwareInfo, logo::OPENWRT_LOGO, system::SystemInfo};

const CYAN: &str = "\x1b[36m";
const RESET: &str = "\x1b[0m";

pub fn render(system: &SystemInfo, hardware: &HardwareInfo) {
    let info = [
        system.unix_name.clone(),
        "-".repeat(system.unix_name.len()),
        format!("{CYAN}{:<14}{RESET} {}", "Model:", system.model),
        format!("{CYAN}{:<14}{RESET} {}", "Firmware:", system.firmware),
        format!("{CYAN}{:<14}{RESET} {}", "Kernel:", system.kernel),
        format!(
            "{CYAN}{:<14}{RESET} {}",
            "Architecture:", system.architecture
        ),
        format!("{CYAN}{:<14}{RESET} {}", "Uptime:", system.uptime),
        format!("{CYAN}{:<14}{RESET} {}", "Memory:", hardware.memory),
    ];

    let logo = OPENWRT_LOGO.trim_matches('\n');

    let logo_width = logo
        .lines()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(0);

    let mut logo_lines = logo.lines();
    let mut info_lines = info.iter();

    loop {
        let left = logo_lines.next();
        let right = info_lines.next();

        if left.is_none() && right.is_none() {
            break;
        }

        println!(
            "{:<width$}    {}",
            left.unwrap_or(""),
            right.map(String::as_str).unwrap_or(""),
            width = logo_width
        );
    }
}
