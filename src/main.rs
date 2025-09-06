#[allow(unused_imports)]
use is_executable::IsExecutable;
use once_cell::sync::Lazy;
use std::env;
use std::io::{self, Write};
use std::path::Path;
use std::{collections::HashMap, path::PathBuf};

static COMMANDS: Lazy<HashMap<&'static str, fn(&str, Vec<&str>)>> = Lazy::new(|| {
    let mut m: HashMap<&'static str, fn(&str, Vec<&str>)> = HashMap::new();
    m.insert("exit", exit_command);
    m.insert("echo", echo_command);
    m.insert("type", type_command);
    return m;
});

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        // Wait for user input
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        call_command(input);
    }
}

fn call_command(input: String) {
    let cmd = input.trim().split(" ").collect::<Vec<&str>>();
    let command = if cmd.len() > 0 { cmd[0] } else { "" };
    let args = if cmd.len() > 1 {
        cmd[1..].to_vec()
    } else {
        vec![]
    };

    if COMMANDS.contains_key(&command) {
        COMMANDS.get(&command).unwrap()(command, args);
    } else if get_external_command(command).is_some() {
        run_external_command(command, args);
    } else {
        not_found_command(command, args);
    }
}

fn exit_command(_command: &str, args: Vec<&str>) -> () {
    let code: i32 = if args.len() > 0 {
        args[0].parse::<i32>().unwrap_or(0)
    } else {
        0
    };
    std::process::exit(code);
}

fn echo_command(_command: &str, args: Vec<&str>) -> () {
    println!("{}", args.join(" "));
}

fn type_command(_command: &str, args: Vec<&str>) -> () {
    let cmd = if args.len() > 0 { args[0] } else { "" };

    if COMMANDS.contains_key(&cmd) {
        println!("{} is a shell builtin", cmd);
        return;
    }

    let ext_cmd = get_external_command(cmd);
    if ext_cmd.is_some() {
        println!("{} is {}", cmd, ext_cmd.unwrap().display());
        return;
    }

    not_found(cmd);
    return;
}

fn run_external_command(command: &str, args: Vec<&str>) -> () {
    let ext_cmd = get_external_command(command);
    if ext_cmd.is_some() {
        std::process::Command::new(command)
            .args(args)
            .spawn()
            .unwrap()
            .wait()
            .unwrap();
    } else {
        not_found(command);
    }
}

fn get_external_command(command: &str) -> Option<PathBuf> {
    let path = env::var("PATH");
    if path.is_ok() {
        let separator = if cfg!(windows) { ";" } else { ":" };
        let paths = path
            .as_ref()
            .unwrap()
            .split(separator)
            .collect::<Vec<&str>>();
        for path in paths {
            let full_path = Path::new(path).join(command);
            if full_path.is_file() && full_path.is_executable() {
                return Some(full_path.to_path_buf());
            }
        }
    }
    return None;
}

fn not_found(command: &str) -> () {
    println!("{}: not found", command);
}

fn not_found_command(command: &str, _args: Vec<&str>) -> () {
    println!("{}: command not found", command);
}
