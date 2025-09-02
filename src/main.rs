#[allow(unused_imports)]
use std::io::{self, Write};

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
    let mut cmd = input.trim().split_whitespace();
    let command = cmd.next();

    match command {
        Some("exit") => {
            let code = cmd.next().unwrap_or("0").parse::<i32>().unwrap_or(0);
            exit_command(code);
        }
        _ => {
            not_found_command(command.unwrap());
        }
    }
}

fn exit_command(code: i32) {
    std::process::exit(code);
}

fn not_found_command(command: &str) {
    println!("{}: command not found", command);
}
