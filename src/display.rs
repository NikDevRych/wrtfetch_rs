use crate::{hardware::HardwareInfo, logo::OPENWRT_LOGO, system::SystemInfo};

pub fn render(system: &SystemInfo, hardware: &HardwareInfo) {
    let info = [
        system.unix_name.clone(),
        "-".repeat(system.unix_name.len()),
        format!("{:<14} {}", "Model:", system.model),
        format!("{:<14} {}", "Firmware:", system.firmware),
        format!("{:<14} {}", "Kernel:", system.kernel),
        format!("{:<14} {}", "Architecture:", system.architecture),
        format!("{:<14} {}", "Uptime:", system.uptime),
        format!("{:<14} {}", "Memory:", hardware.memory),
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
