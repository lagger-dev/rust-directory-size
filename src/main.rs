use walkdir::WalkDir;

fn main() {
    let root = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    let mut bytes = 0u64;
    for entry in WalkDir::new(root) {
        if let Ok(entry) = entry {
            if entry.file_type().is_file() {
                bytes += entry.metadata().map(|value| value.len()).unwrap_or(0);
            }
        }
    }
    println!("{bytes} bytes");
}
