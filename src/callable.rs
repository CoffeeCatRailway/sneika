use std::cmp::Ordering;
use crate::environment::Environment;
use crate::interpreter::Interpreter;
use crate::literal::Literal;
use crate::SneikaError;
use crate::statement::Statement;
use crate::token::Token;

#[derive(Clone, Debug)]
pub enum Callable {
	Function { name: Token, parameters: Vec<Token>, body: Vec<Statement> },
}

impl PartialEq for Callable {
	fn eq(&self, other: &Self) -> bool {
		match (self, other) {
			(Callable::Function { name: nameA, .. }, Callable::Function { name: nameB, ..}) => nameA == nameB,
			_ => false,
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
				interpreter.executeBlock(&body, env)?;
			}
		}
		Ok(Literal::Null)
	}
}
