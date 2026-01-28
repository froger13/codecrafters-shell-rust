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

use std::{
    ffi::OsStr,
    io::Write,
    path::{Path, PathBuf},
};

const BUILTIN_COMMANDS: [&str; 5] = ["echo", "exit", "type", "pwd", "cd"];

enum CommandError {
    NotFound(String),
    NotExistsDirectoryOrFile(String),
    Execute,
}

struct ParsedCommand<'a> {
    name: &'a str,
    args: Vec<&'a str>,
}

impl<'a> ParsedCommand<'a> {
    fn parse(input: &'a str) -> Self {
        let mut tokens = input.split_whitespace();
        let name = tokens.next().unwrap();
        let args = tokens.collect();

        Self { name, args }
    }
}

struct RunnableCommandContext<'a> {
    paths: &'a Vec<PathBuf>,
    home_path: &'a str,
}

trait RunnableCommand {
    fn run(&self, context: RunnableCommandContext) -> Result<(), CommandError>;
}

struct EchoCommand {
    args: Vec<String>,
}

impl EchoCommand {
    pub fn new(args: Vec<String>) -> Self {
        Self { args }
    }
}

impl RunnableCommand for EchoCommand {
    fn run(&self, _context: RunnableCommandContext) -> Result<(), CommandError> {
        let text = self.args.join(" ");
        println!("{}", text);
        Ok(())
    }
}

struct ExitCommand;

impl ExitCommand {
    pub fn new() -> Self {
        Self {}
    }
}

impl RunnableCommand for ExitCommand {
    fn run(&self, _context: RunnableCommandContext) -> Result<(), CommandError> {
        std::process::exit(0);
    }
}

struct TypeCommand {
    executable: String,
}

impl TypeCommand {
    pub fn new(executable: String) -> Self {
        Self { executable }
    }
}

impl RunnableCommand for TypeCommand {
    fn run(&self, context: RunnableCommandContext) -> Result<(), CommandError> {
        if !self.executable.is_empty() {
            let executable = self.executable.to_lowercase();
            if BUILTIN_COMMANDS.contains(&executable.as_str()) {
                println!("{} is a shell builtin", executable);
                return Ok(());
            }

            let candidate = find_executable(context.paths, &executable);

            if candidate.is_none() {
                println!("{}: not found", executable);
                return Ok(());
            }

            let candidate = candidate.unwrap();

            println!("{} is {}", executable, candidate.display());
            Ok(())
        } else {
            println!("type is not valid");
            Ok(())
        }
    }
}

struct PwdCommand;

impl PwdCommand {
    pub fn new() -> Self {
        Self {}
    }
}

impl RunnableCommand for PwdCommand {
    fn run(&self, _context: RunnableCommandContext) -> Result<(), CommandError> {
        let cwd = std::env::current_dir().map_err(|_| CommandError::Execute)?;
        println!("{}", cwd.display());
        Ok(())
    }
}

struct CdCommand {
    new_path: String,
}

impl CdCommand {
    pub fn new(new_path: String) -> Self {
        Self { new_path }
    }
}

impl RunnableCommand for CdCommand {
    fn run(&self, context: RunnableCommandContext) -> Result<(), CommandError> {
        let path = if self.new_path == "~" || self.new_path.is_empty() {
            Path::new(context.home_path)
        } else {
            Path::new(&self.new_path)
        };

        std::env::set_current_dir(&path)
            .map_err(|_| CommandError::NotExistsDirectoryOrFile(self.new_path.clone()))?;
        Ok(())
    }
}

struct ExternalCommand {
    name: String,
    _program: PathBuf,
    args: Vec<String>,
}

impl ExternalCommand {
    pub fn new(name: String, program: PathBuf, args: Vec<String>) -> Self {
        Self {
            name: name,
            _program: program,
            args,
        }
    }
}

impl RunnableCommand for ExternalCommand {
    fn run(&self, _context: RunnableCommandContext) -> Result<(), CommandError> {
        execute_process(&self.name, &self.args)?;
        Ok(())
    }
}

fn resolve_command(
    cmd: ParsedCommand,
    paths: &[PathBuf],
) -> Result<Box<dyn RunnableCommand>, CommandError> {
    match cmd.name {
        "exit" => Ok(Box::new(ExitCommand::new())),
        "echo" => Ok(Box::new(EchoCommand::new(
            cmd.args.into_iter().map(|a| a.to_string()).collect(),
        ))),
        "type" => Ok(Box::new(TypeCommand::new(
            cmd.args.join("").trim().to_string(),
        ))),
        "pwd" => Ok(Box::new(PwdCommand::new())),
        "cd" => Ok(Box::new(CdCommand::new(cmd.args.join("")))),
        other => {
            if let Some(path) = find_executable(paths, other) {
                Ok(Box::new(ExternalCommand::new(
                    cmd.name.to_string(),
                    path,
                    cmd.args.iter().map(|a| a.to_string()).collect(),
                )))
            } else {
                Err(CommandError::NotFound(other.to_string()))
            }
        }
    }
}

struct CommandRunner;

impl CommandRunner {
    pub fn run(
        command: Result<Box<dyn RunnableCommand>, CommandError>,
        context: RunnableCommandContext,
    ) {
        match command {
            Ok(cmd) => {
                if let Err(e) = cmd.run(context) {
                    print_command_error(e);
                }
            }
            Err(e) => print_command_error(e),
        }
    }
}
fn main() {
    let env_path = std::env::var("PATH").unwrap();
    let home_path = std::env::var("HOME").unwrap();

    let paths: Vec<_> = std::env::split_paths(&env_path).collect();

    let stdin = std::io::stdin();
    // let stdout = std::io::stdout();
    print_prompt();

    loop {
        let mut input = String::new();

        stdin.read_line(&mut input).unwrap();

        let parsed_command = ParsedCommand::parse(&input);

        let command = resolve_command(parsed_command, &paths);

        CommandRunner::run(
            command,
            RunnableCommandContext {
                paths: &paths,
                home_path: &home_path,
            },
        );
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

fn find_executable(paths: &[PathBuf], executable: &str) -> Option<PathBuf> {
    let candidate = paths.iter().map(|d| d.join(&executable)).find(|d| {
        d.exists() && d.is_file() && check_execute_permissions(&d.display().to_string())
    })?;

    Some(candidate)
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

fn print_command_error(err: CommandError) {
    match err {
        CommandError::NotFound(cmd) => println!("{}: command not found", cmd),
        CommandError::Execute => println!("can't execute"),
        CommandError::NotExistsDirectoryOrFile(path) => {
            println!("cd: {}: No such file or directory", path)
        }
    }
}

fn execute_process<P>(program: P, args: &[String]) -> Result<(), CommandError>
where
    P: AsRef<OsStr>,
{
    use std::process::Command;

    let mut child = Command::new(program)
        .args(args)
        .spawn()
        .map_err(|_| CommandError::Execute)?;

    child.wait().map_err(|_| CommandError::Execute)?;

    Ok(())
}
