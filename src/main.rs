#![allow(non_snake_case)]

mod token;
mod scanner;
mod parser;
mod interpreter;
mod environment;
mod callable;
mod literal;
mod error;
mod resolver;

use crate::interpreter::Interpreter;
use crate::parser::Parser;
use crate::scanner::Scanner;
use std::io::Write;
use std::process::exit;
use std::{env, fs, io};
use std::rc::Rc;
use colored::Colorize;
use crate::error::SneikaResult;

static PRINT_DEBUG: bool = false;

#[macro_export]
macro_rules! printDebug {
    ($($arg:tt)*) => {
        if crate::PRINT_DEBUG {
            println!($($arg)*);
        }
    };
}

struct Sneika {
    interpreter: Interpreter,
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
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
        self.handleRunError(&content);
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
            
            self.handleRunError(input.trim());
        }
        
        Ok(())
    }
    
    fn handleRunError(&mut self, source: &str) {
        match self.run(source) {
            Ok(_) => (),
            Err(error) => {
                eprintln!("{}", format!("{}", error).red());
                // exit(1);
            },
        }
    }
    
    fn run(&mut self, source: &str) -> SneikaResult<()> {
        let mut scanner = Scanner::new(source.to_string());
        let tokens = scanner.scanTokens()?.iter().map(|t| Rc::new(t.clone())).collect::<Vec<_>>();
        let mut parser = Parser::new(&tokens);
        let statements = parser.parse()?;
        
        let scopes = resolver::resolve(&statements)?;
        self.interpreter.addScopes(&scopes);
        
        self.interpreter.interpret(&statements)?;
        Ok(())
    }
}
