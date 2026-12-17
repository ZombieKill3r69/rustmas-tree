use std::{io::{Write, stdout}, ops::Index, process::exit, sync::OnceLock, thread::sleep, time::Duration};
use rand::{RngExt, random_range, rng};

#[derive(Debug)]
struct Config {
    star:        bool,
    fullscreen:  bool,
    rows:        u32,
    refresh:     f32,
    style:       String,
}

// Make avalable across the whole program
static CONFIG: OnceLock<Config> = OnceLock::new();

fn main() {
    let args: Vec<String> = std::env::args().collect();
    set_config(&args);
    animation_loop();
}

// Populate all of the configuration options
fn set_config(args: &[String]) {

    // Set default values for config
    let mut star: bool = false; // -s
    let mut fullscreen: bool = false; // -f
    let mut rows: u32 = 10; // -r, defaults to 10
    let mut refresh: f32 = 1.0;
    let mut style: String = String::from("default");

    // Iterate through the vector and look for flags
    for (index, arg) in args.iter().enumerate() {
        if arg == "-r" || arg == "--rows" {
            rows = args
                .get(index + 1)
                .and_then(|arg| arg.trim().parse::<u32>().ok())
                .unwrap_or(10);
        } else if arg == "-t" || arg == "--tick-rate" {
            refresh = args
                .get(index + 1)
                .and_then(|arg| arg.trim().parse::<f32>().ok())
                .unwrap_or(1.0);
        } else if arg == "--style" {
            style = args
                .get(index + 1)
                .unwrap_or(&String::from("default"))
                .to_string()
        } else if arg == "-s" || arg == "--star" {
            star = true
        } else if arg == "-f" || arg == "--fullscreen" {
            fullscreen = true
        } else if arg == "-h" || arg == "--help" {
            println!("Sorry i cant help you");
            exit(0x6969);
        }
    }

    let config = Config {
        star:       star,
        fullscreen: fullscreen,
        rows:       rows,
        refresh:    refresh,
        style:      style,
    };

    CONFIG.set(config).expect("CONFIG was already set");
}

fn config() -> &'static Config {
    CONFIG.get().expect("set_args() must be called first")
}

fn animation_loop() {
    let mut frame: String = match config().style.as_str() {
        "default" => gen_default_tree(),
        "cool"    => gen_cool_tree(),
        _         => AHHHHHHH_PANIC(),
    };

    loop {
        clear_terminal();
        stdout().write_all(frame.as_bytes()).unwrap();
        stdout().lock().flush().unwrap();
        frame = randomize_light_color(frame);
        sleep(Duration::from_secs_f32(config().refresh));
    }
}

fn gen_default_tree() -> String {

    let rows: u32 = config().rows;
    let mut tree: String = String::new();

    // Draw tree
    for row in 1..=rows {
        tree.push_str("\x1b[2K");

        // Add star if needed
        if row == 1 && config().star {
            tree.push_str(&draw_star(rows - row));
            continue;
        }

        // Add whitespace buffer
        for _ in 0..rows - row {
            tree.push(' ');
        }

        // Add tree
        for _ in 0..(2 * row - 1) {
            tree.push_str(&gen_part());
        }

        tree.push('\n'); // Newline becuase println! is not used
    }

    // Draw pot/stump
    for _ in 1..calc_trunc_offset(rows) {
        print!(" ")
    }
    tree.push('#');

    return tree
}

fn gen_cool_tree() -> String {

    let rows: u32 = config().rows;
    let mut tree: String = String::new();

    // Draw tree
    for row in 1..=rows {
        tree.push_str("\x1b[2K");

        // Add star if needed
        if row == 1 && config().star {
            tree.push_str(&draw_star(rows - row));
            continue;
        }

        // Add whitespace buffer
        for _ in 0..(rows.saturating_sub((row - 1) / 2 + 1)) + u32::from(row == 1) {
            tree.push(' ');
        }

        // Add tree
        for _ in 0..(2 * (row / 2) + 1) {
            tree.push_str(&gen_part());
        }

        tree.push('\n'); // Newline becuase println! is not used
    }

    // Draw pot/stump
    for _ in 1..calc_trunc_offset(rows) {
        print!(" ")
    }
    tree.push('#');

    return tree
}

fn draw_star(n: u32) -> String {
    let mut string: String = String::new();

    for _ in 0..(2 * n / 2) {
        string.push(' ');
    }
    println!("\x1b[93m*\x1b[0m");

    string
}

fn calc_trunc_offset(n: u32) -> u32 {
    return 2 * n / 2
}

fn gen_part() -> String {

    let rand_num: u8 = rng().random_range(1..=100);
    let mut part: String = String::new();

    if (0..=81).contains(&rand_num) {
        part.push_str("\x1b[32m`\x1b[0m");
    } else {
        part.push_str("\x1b[31mO\x1b[0m");
    }

    part
}

fn randomize_light_color(input: String) -> String {

    let mut output: String = String::new();
    let options: [String; 3] = [
        String::from("\x1b[91mO\x1b[0m"),
        String::from("\x1b[94mO\x1b[0m"),
        String::from("\x1b[92mO\x1b[0m"),
    ];

    for char in input.chars() {
        if char == 'O' {
            output.push_str(&options.index(random_range(0..=2)));
        } else {
            output.push(char);
        }
    }

    output
}

fn clear_terminal() {
    print!("\x1B[2J\x1B[H");
}

#[allow(unreachable_code)]
#[allow(non_snake_case)]
fn AHHHHHHH_PANIC() -> String {
    println!("I dont think that you know what you are doing becuase that was not correct");
    exit(0x6969);
    String::from("Please stop doing that")
}

