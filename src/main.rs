mod d01 {
    pub mod solution;
}
mod d02 {
    pub mod solution;
}
mod d03 {
    pub mod solution;
}
mod d04 {
    pub mod solution;
}
mod util {
    pub mod file;
}

use d04::solution::{first, second};

fn main() {
    println!("{}-{}", first(), second());
}
