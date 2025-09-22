use std::collections::HashSet;
#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    // Uncomment this block to pass the first stage
    print!("$ ");

    io::stdout().flush().unwrap();

    let mut commands: HashSet<&'static str> = HashSet::new();
    // Wait for user input
    loop {
        let stdin = io::stdin();
        let mut input = String::new();
        stdin.read_line(&mut input).unwrap();

        if !commands.contains(&input.trim()) {
            println!("{}: command not found", input.trim());
            print!("$ ");
            io::stdout().flush().unwrap();
        }
    }
}
