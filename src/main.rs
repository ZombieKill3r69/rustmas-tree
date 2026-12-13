enum Part {
    Tree,
    Ball,
    Star,
}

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
            print!("{}", gen_part(Part::Tree));
        }

        print!("\n")
    }
}

fn gen_part(part: Part) -> String {

    match part {
        Part::Tree => "`",
        Part::Ball => "O",
        Part::Star => "*",
    }.to_string()

}

