mod hardware;
mod system;
mod utils;

fn main() {
    let system = system::collect();
    let hardware = hardware::collect();
    let bar = "-".repeat(system.unix_name.len());

    println!("{}", system.unix_name);
    println!("{bar}");
    println!("{:<12} {}", "Model:", system.model);
    println!("{:<12} {}", "Firmware:", system.firmware);
    println!("{:<12} {}", "Kernel:", system.kernel);
    println!("{:<12} {}", "Architecture:", system.architecture);
    println!("{:<12} {}", "Uptime:", system.uptime);
    println!("{:<12} {}", "Memory:", hardware.memory);
}
