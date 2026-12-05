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
    id: i32,
    count: i32,
}

type Queue = [Counter; 3];

trait UpdateQueue<T, Q> {
    fn new_top() -> Self;
    fn new_bottom() -> Self;

    fn update_top(&mut self, value: Q);
    fn update_bottom(&mut self, value: Q);
}

impl UpdateQueue<Queue, Counter> for Queue {
    fn new_top() -> Self {
        [
            Counter {
                id: 0,
                count: i32::MIN,
            },
            Counter {
                id: 0,
                count: i32::MIN,
            },
            Counter {
                id: 0,
                count: i32::MIN,
            },
        ]
    }

    fn new_bottom() -> Self {
        [
            Counter {
                id: 0,
                count: i32::MAX,
            },
            Counter {
                id: 0,
                count: i32::MAX,
            },
            Counter {
                id: 0,
                count: i32::MAX,
            },
        ]
    }

    fn update_top(&mut self, value: Counter) {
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

    fn update_bottom(&mut self, value: Counter) {
        if value.count > self[2].count {
            return;
        }

        let mut i = 2;
        while i > 0 && self[i - 1].count > value.count {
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

    let mut top_queue = Queue::new_top();
    let mut bottom_queue = Queue::new_bottom();
    let mut i = 0;
    while i < MAX_VALUE {
        top_queue.update_top(Counter {
            id: i as i32,
            count: occurences[i] as i32,
        });

        if occurences[i] > 0 {
            bottom_queue.update_bottom(Counter {
                id: i as i32,
                count: occurences[i] as i32,
            });
        }
        i += 1;
    }

    println!("top 3 elements:");
    for c in top_queue {
        println!("{} ({} occurences)", c.id, c.count);
    }

    println!(
        "result (top 3): {}",
        top_queue[0].id * top_queue[1].id * top_queue[2].id
    );

    println!("bottom 3 elements:");
    for c in bottom_queue {
        println!("{} ({} occurences)", c.id, c.count);
    }

    println!(
        "result (bottom 3): {}",
        bottom_queue[0].id * bottom_queue[1].id * bottom_queue[2].id
    );
}
