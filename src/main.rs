/*
Notes:
- el stdout es un buffer, por lo cual espera a tener todo llisto para poder mostrar en conosola
por eso si hacemos un print, sin nl, este no se mostrara hasta tener todo el buffer completo

- flush, es para terminar el buffer y asi inmediatamente mostrar todo lo que tenemos en el buffer
de stdout en ese momento
*/

/*
Mejoras:
- Vi en un ejemplo que guardar todo en una struct de commando es mejor que solo tratarlo como
un simple string. Asi se pone en practica la poo

*/

use std::io::Write;

const BUILTIN_COMMANDS: [&str; 3] = ["echo", "exit", "type"];

struct Command<'a> {
    name: &'a str,
    args: Vec<&'a str>,
}

impl<'a> Command<'a> {
    pub fn parse(input: &'a str) -> Self {
        let mut tokens = input.split_whitespace();

        let name = tokens.next().unwrap();

        let args = tokens.collect();

        Self { name, args }
    }
}

fn main() {
    let env_path = std::env::var("PATH").unwrap();
    let paths: Vec<_> = std::env::split_paths(&env_path).collect();

    // iniciamos el stdout buffer
    print_prompt();
    // interface to input
    let stdin = std::io::stdin();

    loop {
        let mut input = String::new();
        // read user line
        // leemos el buffer de lectura
        stdin.read_line(&mut input).unwrap();

        let command = Command::parse(&input);

        match command.name {
            "exit" => exit(),
            "echo" => println!("{}", command.args.join(" ")),
            "type" => {
                let command_find = command.args.join("");

                if BUILTIN_COMMANDS.contains(&command_find.as_str()) {
                    println!("{} is a shell builtin", command_find);
                    print_prompt();
                    continue;
                }

                let command_found = paths.iter().find_map(|p| {
                    if p.display().to_string().contains(&command_find) {
                        Some(p.display())
                    } else {
                        None
                    }
                });

                if command_found.is_none() {
                    command_not_found(&command_find);
                    print_prompt();
                    continue;
                }

                println!("{} is {}", command_find, command_found.unwrap());
            }
            _ => command_not_found(&command.name),
        }

        print_prompt();
    }
}

fn print_prompt() {
    print!("$ ");
    flush();
}

fn flush() {
    std::io::stdout().flush().unwrap();
}

fn exit() -> ! {
    std::process::exit(0)
}

fn command_not_found(command: &str) {
    println!("{}: not found", command);
}
