use rand::{RngExt, rng};

fn main() {
    let height: u32 = 10;
    draw_tree(height);
}

fn draw_tree(rows: u32) -> () {
    for row in 1..rows {
        for _ in 0..rows - row {
            print!(" ");
        }

        for _ in 0..(2 * row - 1) {
            print!("{}", gen_part());
        }

        print!("\n")
    }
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

