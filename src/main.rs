use std::sync::OnceLock;
use rand::{RngExt, rng};

#[derive(Debug)]
struct Config {
    rows: u32,
    star: bool,
    color: bool,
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

    let mut rows: u32 = 0; // -r
    let mut star: bool = false; // -s
    let mut color: bool = false; // -c

    for (index, arg) in args.iter().enumerate() {
        if arg == "-r" || arg == "--rows" {
            rows = args
                .get(index + 1)
                .and_then(|arg| arg.trim().parse::<u32>().ok())
                .unwrap_or(10);
        } else if arg == "-s" || arg == "--star" {
            star = true
        } else if arg == "-c" || arg == "--color" || arg == "--colour" {
            color = true;
        } else if arg == "-h" || arg == "--help" {
            println!("Sorry i cant help you")
        }
    }

    let config = Config {
        rows: rows,
        star: star,
        color: color,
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

    if get_args().color {
        if (0..=81).contains(&rand_num) {
            part.push_str("\x1b[32m`\x1b[0m");
        } else {
            part.push_str("\x1b[31mO\x1b[0m");
        }
    } else {
        if (0..=81).contains(&rand_num) {
            part.push_str("`");
        } else {
            part.push_str("O");
        }
    }

    part
}

