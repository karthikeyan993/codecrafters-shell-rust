#[allow(unused_imports)]
use std::io::{self, Write};
use std::process;

fn main() {
    loop {
        let mut input = String::new();
        print!("$ ");
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut input).unwrap();
        match input.trim() {
            "exit" => process::exit(0),
            _ => println!("{}: command not found", input.trim()),
        }
    }
}
