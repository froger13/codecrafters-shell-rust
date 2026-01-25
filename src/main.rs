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
    print_begin();
    let mut commands: HashSet<&'static str> = HashSet::new();

    commands.insert("exit");
    // interface to input
    let stdin = io::stdin();

    loop {
        let mut input = String::new();
        // read user line
        // leemos el buffer de lectura
        stdin.read_line(&mut input).unwrap();

        match input.trim().to_lowercase().as_str() {
            "exit" => std::process::exit(0),
            _ => {
                println!("{}: command not found", input.trim());
                print_begin();
            }
        }
    }
}

fn print_begin() {
    print!("$ ");
    flush();
}

fn flush() {
    io::stdout().flush().unwrap();
}
