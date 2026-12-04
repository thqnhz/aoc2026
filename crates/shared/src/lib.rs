use std::fs;
use std::path::PathBuf;

pub fn read_file(file_path: PathBuf) -> String {
    fs::read_to_string(file_path)
        .expect("cannot read input.txt")
        .trim()
        .to_string()
}
