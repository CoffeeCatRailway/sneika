use crate::SneikaError;
use crate::environment::Environment;
use crate::interpreter::Interpreter;
use crate::literal::Literal;
use crate::token::{Statement, Token};
use std::cmp::Ordering;
use std::fmt::Display;

#[derive(Clone, Debug)]
pub enum Callable {
	Function { name: Token, parameters: Vec<Token>, body: Vec<Statement> },
}

impl Display for Callable {
	fn fmt(&self, fmt: &mut std::fmt::Formatter) -> Result<(), std::fmt::Error> {
		match self {
			Callable::Function { name, .. } => write!(fmt, "<fanke {}>", name.lexeme),
		}
	}
}

impl PartialEq for Callable {
	fn eq(&self, other: &Self) -> bool {
		match (self, other) {
			(Callable::Function { name: nameA, .. }, Callable::Function { name: nameB, ..}) => nameA == nameB,
			// _ => false,
		}
	}
}

impl PartialOrd for Callable {
	fn partial_cmp(&self, _: &Self) -> Option<Ordering> {
		None
	}
}

impl Callable {
	pub fn arity(&self) -> usize {
		match self {
			Callable::Function { parameters, .. } => parameters.len(),
		}
	}
	
	pub fn call(&self, interpreter: &mut Interpreter, arguments: Vec<Literal>) -> Result<Literal, SneikaError> {
		match self {
			Callable::Function { parameters, body, .. } => {
				let mut env = Environment::withEnclosing(interpreter.env.clone());
				for i in 0..parameters.len() {
					env.define(parameters.get(i).unwrap().lexeme.clone(), arguments.get(i).unwrap().clone());
				}
				if let Some(ret) = interpreter.executeBlock(&body, env)? {
					return Ok(ret);
				}
			}
		}
		Ok(Literal::Null)
	}
}
