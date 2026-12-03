use lexer::tokenize;
use parser::Parser;
use std::io::{Write, stdin, stdout};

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

            let mut parser = Parser::new();
            execute_code(&source_code, &mut parser);
        }
        "repl" => {
            println!("Welcome to Azurite REPL!");
            println!("Type 'exit' to quit.");

            let mut parser = Parser::new();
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

                execute_code(trimmed, &mut parser);
            }
        }
        _ => {
            eprintln!("Unknown command: {}", args[0]);
            std::process::exit(1);
        }
    }
}

// Shared Function so when change/add to the interpreter, we only change it in on place
fn execute_code(src: &str, parser: &mut Parser) {
    let tokens = tokenize(src).unwrap_or_else(|error| {
        println!("{error}");
        vec![]
    });

    println!("{:#?}", parser.produce_ast(tokens));
}
