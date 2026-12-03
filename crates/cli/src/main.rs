use lexer::{TokenType, tokenize};
use std::{
    io::{Write, stdin, stdout},
    process::exit,
};

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();

    if args.is_empty() {
        eprintln!("Usage: azurite <command> [args]");
        std::process::exit(1);
    }

    match args[0].as_ref() {
        "run" => {
            if args.len() < 2 {
                eprintln!("Usage: azurite run <source_file>");
                std::process::exit(1);
            }

            let source_file = &args[1];
            let source_code =
                std::fs::read_to_string(source_file).expect("Failed to read source file");

            let tokens = match tokenize(&source_code) {
                Ok(toks) => toks,
                Err(error) => {
                    println!("{error}");
                    exit(65)
                }
            };

            for token in tokens {
                println!("{token}");
            }
        }
        "repl" => {
            println!("Welcome to Azurite REPL!");
            println!("Type 'exit' to quit.");

            let mut input = String::new();
            loop {
                input.clear();
                print!("> ");
                stdout().flush().unwrap();
                stdin().read_line(&mut input).unwrap();

                let trimmed = input.trim();
                if trimmed == "exit" {
                    break;
                }

                let tokens = tokenize(trimmed).unwrap_or_else(|error| {
                    println!("{error}");
                    vec![]
                });
                for token in tokens {
                    if token.kind == TokenType::EOF {
                        continue;
                    }
                    println!("{token}");
                }
            }
        }
        _ => {
            eprintln!("Unknown command: {}", args[0]);
            std::process::exit(1);
        }
    }
}
