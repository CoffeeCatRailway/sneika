use crate::literal::Literal;
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::rc::Rc;

#[derive(Debug)]
pub enum SneikaError {
    Scanner(usize, String),
    Parser(usize, String),
    Interpreter(usize, String),
    Environment(String),
    Resolver(usize, String),
    Return(Rc<Literal>),
}

impl Display for SneikaError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            SneikaError::Scanner(line, reason) => write!(f, "Scanning error on line {}: {}", line, reason),
            SneikaError::Parser(line, reason) => write!(f, "Parser error on line {}: {}", line, reason),
            SneikaError::Interpreter(line, reason) => write!(f, "Interpreter error on line {}: {}", line, reason),
            SneikaError::Environment(reason) => write!(f, "Environment error: {}", reason),
            SneikaError::Resolver(line, reason) => write!(f, "Resolver error on line {}: {}", line, reason),
            SneikaError::Return(_) => write!(f, "How have you done this?"),
        }
    }
}

impl Error for SneikaError {}

pub type SneikaResult<T> = Result<T, SneikaError>;
