use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

const MAX_VALUE: usize = 1000;

type InputData = Vec<u32>;

fn load_input_file(path: &Path) -> InputData {
    let mut content = String::new();
    match File::open(path) {
        Err(why) => panic!("missing input {}: {}", path.display(), why),
        Ok(file) => file,
    }
    .read_to_string(&mut content)
    .unwrap_or_else(|why| panic!("could not read the input {}: {}", path.display(), why));

    content
        .split_ascii_whitespace()
        .map(|line| line.parse().unwrap())
        .collect()
}

fn handle_args() -> InputData {
    let mut args = std::env::args();
    let exec = args.next().unwrap();
    let input_path: PathBuf = args
        .next()
        .unwrap_or_else(|| panic!("usage: {} path-to-input-file", exec))
        .into();

    load_input_file(&input_path)
}

#[derive(Clone, Copy, Default)]
struct Counter {
    id: u32,
    count: u32,
}

type Top3Queue = [Counter; 3];

trait UpdateQueue<T, Q> {
    fn update(&mut self, value: Q);
}

impl UpdateQueue<[Counter; 3], Counter> for Top3Queue {
    fn update(&mut self, value: Counter) {
        if value.count < self[2].count {
            return;
        }

        let mut i = 2;
        while i > 0 && self[i - 1].count < value.count {
            self[i] = self[i - 1];
            i -= 1;
        }
        self[i] = value;
    }
}

fn main() {
    let input = handle_args();
    let mut occurences: [u32; MAX_VALUE] = [0; MAX_VALUE];

    for i in input {
        occurences[i as usize] += 1;
    }

    let mut queue = Top3Queue::default();
    let mut i = 0;
    while i < MAX_VALUE {
        queue.update(Counter {
            id: i as u32,
            count: occurences[i],
        });
        i += 1;
    }

    println!("top 3 elements:");
    for c in queue {
        println!("{} ({} occurences)", c.id, c.count);
    }

    println!("result: {}", queue[0].id * queue[1].id * queue[2].id);
}
