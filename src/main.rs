use std::sync::OnceLock;
use rand::{RngExt, rng};

#[derive(Debug)]
struct Config {
    rows: u32,
}

// Make avalable across the whole program
static CONFIG: OnceLock<Config> = OnceLock::new();

fn main() {
    let args: Vec<String> = std::env::args().collect();
    set_args(&args);
    draw_tree(get_args().rows);
}

// Populate all of the configuration options
fn set_args(args: &[String]) {
    let config = Config {
        rows: args
            .get(1)
            .and_then(|arg| arg.trim().parse::<u32>().ok())
            .unwrap_or(10),
    };

    CONFIG.set(config).expect("CONFIG was already set");
}

fn get_args() -> &'static Config {
    CONFIG.get().expect("set_args() must be called first")
}

fn draw_tree(rows: u32) -> () {
    // Draw tree
    for row in 1..=rows {
        for _ in 0..rows - row {
            print!(" ");
        }

        for _ in 0..(2 * row - 1) {
            print!("{}", gen_part());
        }

        print!("\n")
    }

    // Draw pot/stump
    for _ in 1..calc_trunc_offset(rows) {
        print!(" ")
    }
    print!("#")
}

fn calc_trunc_offset(n: u32) -> u32 {
    return 2 * n / 2
}

fn gen_part() -> String {

    let rand_num: u8 = rng().random_range(1..=100);
    let mut part: String = String::new();

    if (0..=80).contains(&rand_num) {
        part.push('`');
    } else {
        part.push('O');
    }

    part
}

