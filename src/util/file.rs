use std::{
    fs::{self, File},
    io::{self, BufRead, BufReader},
};

pub fn read(path: &str) -> String {
    fs::read_to_string(path).expect("file read error")
}

pub fn read_lines(path: &str) -> io::Result<Vec<String>> {
    BufReader::new(File::open(path)?).lines().collect()
}

pub fn reader(path: &str) -> BufReader<File> {
    BufReader::new(File::open(path).unwrap())
}
