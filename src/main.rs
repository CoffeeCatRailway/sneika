#![allow(non_snake_case)]

mod token;
mod scanner;
mod expression;
mod parser;
mod interpreter;
mod statement;
mod environment;
mod callable;
mod literal;

use std::{env, fs, io};
use std::fmt::Display;
use std::io::Write;
use std::process::exit;
use crate::interpreter::Interpreter;
use crate::parser::Parser;
use crate::scanner::Scanner;
use crate::token::{Token, TokenType};

#[derive(Debug)]
pub struct SneikaError {
    line: usize,
    location: Option<String>,
    message: String,
}

impl SneikaError {
    fn withoutLocation(line: usize, message: &str) -> SneikaError {
        SneikaError {
            line,
            location: None,
            message: String::from(message),
        }
    }
    
    fn withLocation(line: usize, location: Option<&str>, message: &str) -> SneikaError {
        SneikaError {
            line,
            location: location.map(|s| String::from(s)),
            message: String::from(message),
        }
    }
    
    fn withToken(token: &Token, message: &str) -> SneikaError {
        SneikaError {
            line: token.line,
            location: if token.tokenType == TokenType::EOF {
                Some("eof".to_string())
            } else {
                Some(token.lexeme.to_string())
            },
            message: String::from(message),
        }
    }
    
    fn format(&self) -> String {
        match &self.location {
            None => format!("[line {}] Error: {}", self.line, self.message),
            Some(l) => format!("[line {}] Error at {}: {}", self.line, l, self.message),
        }
    }
}

impl Display for SneikaError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.format())
    }
}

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
                eprintln!("{}", error);
                exit(1);
            },
        }
    }
    
    fn run(&mut self, source: &str) -> Result<(), SneikaError> {
        let mut scanner = Scanner::new(source.to_string());
        let tokens = scanner.scanTokens()?;
        let mut parser = Parser::new(tokens.clone());
        let statements = parser.parse()?;
        
        self.interpreter.interpret(&statements)?;
        Ok(())
    }
}
