use std::cmp::Ordering;
use crate::environment::Environment;
use crate::interpreter::Interpreter;
use crate::literal::Literal;
use crate::SneikaError;
use crate::statement::Statement;
use crate::token::Token;

#[derive(Clone, Debug)]
pub struct Callable {
	name: Token,
	parameters: Vec<Token>,
	body: Vec<Statement>,
}

impl PartialEq for Callable {
	fn eq(&self, _: &Self) -> bool {
		false
	}
}

impl PartialOrd for Callable {
	fn partial_cmp(&self, _: &Self) -> Option<Ordering> {
		None
	}
}

impl Callable {
	pub fn new(name: Token, parameters: Vec<Token>, body: Vec<Statement>) -> Callable {
		Callable {
			name,
			parameters,
			body,
		}
	}
	
	pub fn arity(&self) -> usize {
		self.parameters.len()
	}
	
	pub fn call(&self, interpreter: &mut Interpreter, arguments: Vec<Literal>) -> Result<Literal, SneikaError> {
		let mut env = Environment::withEnclosing(interpreter.env.clone());
		for i in 0..self.parameters.len() {
			env.define(self.parameters.get(i).unwrap().lexeme.clone(), arguments.get(i).unwrap().clone());
		}
		interpreter.executeBlock(&self.body, env)?;
		Ok(Literal::Null)
	}
}