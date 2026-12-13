pub fn read_path(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|_| "Unknown".to_string())
}
