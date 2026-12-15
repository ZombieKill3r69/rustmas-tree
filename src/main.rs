use rand::{RngExt, rng};

fn main() {
    let height: u32 = 10;
    draw_tree(height);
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

