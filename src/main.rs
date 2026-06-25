mod command;
mod error;
mod executor;
mod history;
mod parser;

use executor::Executor;
use parser::Parser;
use std::io::{self, Write};

fn main() {
    println!("==============================");
    println!("        MiniShell-RS");
    println!("   Rust Custom Shell Project");
    println!("==============================");
    println!("type help for commands");

    let parser = Parser::new();
    let mut executor = Executor::new();

    loop {
        print!("MiniShell> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();

        match io::stdin().read_line(&mut input) {
            Ok(_) => {}
            Err(e) => {
                eprintln!("input error: {}", e);
                continue;
            }
        }

        let input = input.trim();

        if input.is_empty() {
            continue;
        }

        executor.history.add(input.to_string());

        if input.contains("|") {
            match parser.parse_pipe(input) {
                Ok(pipe) => {
                    if let Err(e) = executor.execute_pipe(pipe) {
                        eprintln!("{}", e);
                    }
                }
                Err(e) => {
                    eprintln!("{}", e);
                }
            }
            continue;
        }

        match parser.parse(input) {
            Ok(command) => match executor.execute(command) {
                Ok(exit) => {
                    if exit {
                        println!("Bye!");
                        break;
                    }
                }
                Err(e) => {
                    eprintln!("{}", e);
                }
            },

            Err(e) => {
                eprintln!("{}", e);
            }
        }
    }
}
