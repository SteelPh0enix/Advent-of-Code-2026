use std::path::Path;

pub fn read(path: &Path) -> String {
    std::fs::read_to_string(path)
        .unwrap_or_else(|why| panic!("could not read the input {}: {}", path.display(), why))
}

pub fn from_args() -> String {
    let mut args = std::env::args();
    let exec = args.next().unwrap();
    let input_path = args
        .next()
        .unwrap_or_else(|| panic!("usage: {} path-to-input-file", exec));
    read(Path::new(&input_path))
}
