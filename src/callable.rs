use crate::environment::Environment;
use crate::error::{Result, SneikaError};
use crate::interpreter::Interpreter;
use crate::literal::Literal;
use crate::token::{Statement, Token};
use std::cell::RefCell;
use std::cmp::Ordering;
use std::fmt::Display;
use std::rc::Rc;

#[derive(Clone, Debug)]
pub enum Callable {
	Function { name: Token, parameters: Rc<Vec<String>>, body: Rc<Vec<Statement>> },
}

impl Display for Callable {
	fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::fmt::Result {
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
	
	pub fn call(&self, interpreter: &mut Interpreter, arguments: &Vec<Rc<Literal>>) -> Result<Rc<Literal>> {
		match self {
			Callable::Function { parameters, body, .. } => {
				let mut env = Environment::withEnclosing(interpreter.env.clone());
				parameters.iter()
					.zip(arguments)
					.for_each(|(parameter, argument)| {env.define(parameter, argument.clone())});
				
				let result = interpreter.executeBlock(body, Rc::new(RefCell::new(env)));
				match result {
					Ok(()) => Ok(Rc::from(Literal::Null)),
					Err(SneikaError::Return(v)) => Ok(v),
					Err(e) => Err(e),
				}
			}
		}
	}
}
