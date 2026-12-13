fn main() {
    let hostname = whoami::hostname().expect("Can't read machine hostname");
    let username = whoami::username().expect("Can't read machine username");

    let unix_name = format!("{username}@{hostname}");
    let bar = "-".repeat(unix_name.len());

    println!("{unix_name}");
    println!("{bar}");
}
