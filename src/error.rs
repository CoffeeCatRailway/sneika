use crate::literal::Literal;
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::rc::Rc;

#[derive(Debug)]
pub enum SneikaError {
    Scanner(Option<usize>, String),
    Parser(Option<usize>, String),
    Interpreter(Option<usize>, String),
    Environment(String),
    Resolver(Option<usize>, String),
    Return(Rc<Literal>),
}

impl Display for SneikaError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            SneikaError::Scanner(line, reason) => match line {
                Some(line) => write!(f, "Scanning error on line {}: {}", line, reason),
                None => write!(f, "Scanning error: {}", reason),
            },
            SneikaError::Parser(line, reason) => match line {
                Some(line) => write!(f, "Parser error on line {}: {}", line, reason),
                None => write!(f, "Parser error: {}", reason),
            },
            SneikaError::Interpreter(line, reason) => match line {
                Some(line) => write!(f, "Interpreter error on line {}: {}", line, reason),
                None => write!(f, "Interpreter error: {}", reason),
            },
            SneikaError::Environment(reason) => write!(f, "Environment error: {}", reason),
            SneikaError::Resolver(line, reason) => match line {
                Some(line) => write!(f, "Resolver error on line {}: {}", line, reason),
                None => write!(f, "Resolver error: {}", reason),
            },
            SneikaError::Return(_) => write!(f, "How have you done this?"),
        }
    }
}

impl Error for SneikaError {}

pub type SneikaResult<T> = Result<T, SneikaError>;
