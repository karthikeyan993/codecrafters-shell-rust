#[allow(unused_imports)]
use std::io::{self, Write};
use std::process;

fn print_echo(input: &str) {
    println!("{}", input)
}

fn main() {
    loop {
        let mut input = String::new();
        let commands = ["exit", "echo", "type"];
        print!("$ ");
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut input).unwrap();
        let words: Vec<&str> = input.split_whitespace().collect();
        match words[0] {
            "exit" => process::exit(0),
            "echo" => println!("{}", words[1..].join(" ")),
            "type" => {
                if commands.contains(&words[1]) {
                    println!("{} is a shell builtin", words[1]);
                } else {
                    println!("{}: not found", words[1]);
                }
            }
            _ => println!("{}: command not found", input.trim()),
        }
    }
}
