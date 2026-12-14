mod display;
mod hardware;
mod logo;
mod system;
mod utils;

fn main() {
    let system = system::collect();
    let hardware = hardware::collect();

    display::render(&system, &hardware);
}
