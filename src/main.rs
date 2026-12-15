#![allow(non_snake_case)]

mod token;
mod scanner;
mod expression;
mod ast_printer;
mod parser;
mod interpreter;
mod statement;
mod environment;

use std::{env, fs, io};
use std::any::Any;
use std::cell::RefCell;
use std::fmt::Debug;
use std::io::Write;
use std::process::exit;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use crate::ast_printer::AstPrinter;
use crate::expression::Expression;
use crate::interpreter::Interpreter;
use crate::parser::Parser;
use crate::scanner::Scanner;
use crate::token::{Token, TokenType};

static mut ERROR_GENERAL: bool = false;
static mut ERROR_RUNTIME: bool = false;

pub fn errorRuntime(message: &str) {
    eprintln!("{}", message);
    unsafe { ERROR_RUNTIME = true }
}

fn errorToken(token: &Token, message: &str) {
    if token.tokenType == TokenType::EOF {
        report(token.line, " at end", message);
    } else {
        report(token.line, format!(" at '{}'", token.lexeme).as_str(), message);
    }
}

fn errorGeneric(line: usize, message: &str) {
    report(line, "", message);
}

fn report(line: usize, location: &str, message: &str) {
    println!("[line {}] Error{}: {}", line, location, message);
    unsafe { ERROR_GENERAL = true }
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
        self.run(&content);
        let errorGeneral = unsafe { ERROR_GENERAL };
        if errorGeneral {
            exit(65);
        }
        let errorRuntime = unsafe { ERROR_RUNTIME };
        if errorRuntime {
            exit(70);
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
            unsafe { ERROR_GENERAL = false; }
        }
        
        Ok(())
    }
    
    fn run(&mut self, source: &str) {
        let mut scanner = Scanner::new(source.to_string());
        let tokens = scanner.scanTokens();
        let mut parser = Parser::new(tokens.clone());
        let statements = parser.parse();
        
        let errorGeneral = unsafe { ERROR_GENERAL };
        if errorGeneral {
            return;
        }
        
        // for token in tokens {
        //     println!("{:?}", token);
        // }
        // println!("{:?}", (AstPrinter {}).print(&expression))
        self.interpreter.interpret(&statements);
    }
}
