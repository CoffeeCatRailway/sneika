#![allow(non_snake_case)]

mod token;
mod scanner;
mod expression;
mod ast_printer;
mod parser;
mod interpreter;
mod statement;
mod environment;
mod error_handler;
mod callable;
mod literal;

use std::{env, fs, io};
use std::io::Write;
use std::process::exit;
use crate::interpreter::Interpreter;
use crate::parser::Parser;
use crate::scanner::Scanner;

struct Sneika {
    interpreter: Interpreter,
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    // println!("{:?}", args);
    let mut sneika = Sneika::new();
    
    if args.len() > 1 { // Handle args later
        println!("Usage: sneika [script]");
        exit(64);
    } else if args.len() == 1 {
        sneika.runFile(&args[0])?;
    } else {
        sneika.runPrompt()?;
    }
    
    Ok(())
}

impl Sneika {
    fn new() -> Sneika {
        Sneika {
            interpreter: Interpreter::new(),
        }
    }
    
    fn runFile(&mut self, path: &str) -> io::Result<()> {
        println!("Running script: {}", path);
        let content = fs::read_to_string(path)?;
        self.run(&content);
        
        if error_handler::hadError() {
            exit(65);
        }
        Ok(())
    }
    
    fn runPrompt(&mut self) -> io::Result<()> {
        println!("Starting Sneika prompt...");
        let mut input = String::new();
        let stdin = io::stdin();
        
        loop {
            print!("> ");
            io::stdout().flush()?;
            
            input.clear();
            let bytesRead = stdin.read_line(&mut input)?;
            if bytesRead == 0 {
                break;
            }
            
            self.run(input.trim());
            error_handler::setError(false);
        }
        
        Ok(())
    }
    
    fn run(&mut self, source: &str) {
        let mut scanner = Scanner::new(source.to_string());
        let tokens = scanner.scanTokens();
        let mut parser = Parser::new(tokens.clone());
        let statements = parser.parse();
        
        if error_handler::hadError() {
            return;
        }
        
        self.interpreter.interpret(&statements);
    }
}
