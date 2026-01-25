use std::collections::HashSet;
#[allow(unused_imports)]
use std::io::{self, Write};

/*
Notes:
- el stdout es un buffer, por lo cual espera a tener todo llisto para poder mostrar en conosola
por eso si hacemos un print, sin nl, este no se mostrara hasta tener todo el buffer completo

- flush, es para terminar el buffer y asi inmediatamente mostrar todo lo que tenemos en el buffer
de stdout en ese momento
*/

fn main() {
    // iniciamos el stdout buffer
    print_prompt();
    // interface to input
    let stdin = io::stdin();

    loop {
        let mut input = String::new();
        // read user line
        // leemos el buffer de lectura
        stdin.read_line(&mut input).unwrap();

        let tokens: Vec<&str> = input.split_whitespace().collect();

        let command = tokens[0].trim().to_lowercase();

        match command.as_str() {
            "exit" => exit(),
            "echo" => println!("{}", tokens[1..].join(" ")),
            _ => {
                println!("{}: command not found", command);
                print_prompt();
            }
        }

        print_prompt();
    }
}

fn print_prompt() {
    print!("$ ");
    flush();
}

fn flush() {
    io::stdout().flush().unwrap();
}

fn exit() -> ! {
    std::process::exit(0)
}
