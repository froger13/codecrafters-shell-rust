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
                let command_to_find = command.args.join("");

                if command_to_find.is_empty() {
                    println!("type is not valid");
                    print_prompt();
                    continue;
                }

                if BUILTIN_COMMANDS.contains(&command_to_find.as_str()) {
                    println!("{} is a shell builtin", command_to_find);
                    print_prompt();
                    continue;
                }

                let candidate = paths.iter().map(|d| d.join(&command_to_find)).find(|d| {
                    d.exists() && d.is_file() && check_execute_permissions(&d.display().to_string())
                });

                if candidate.is_none() {
                    println!("{}: not found", command_to_find);
                    print_prompt();
                    continue;
                }

                let candidate = candidate.unwrap();
                println!("{} is {}", command_to_find, candidate.display());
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
    println!("{}: command not found", command);
}

fn check_execute_permissions(path: &str) -> bool {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    let metadata = fs::metadata(path).ok();

    match metadata {
        Some(meta) => {
            let permissions = meta.permissions();
            permissions.mode() & 0o111 != 0
        }
        None => false,
    }
}
