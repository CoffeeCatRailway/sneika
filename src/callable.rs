use std::cmp::Ordering;
use crate::environment::Environment;
use crate::interpreter::Interpreter;
use crate::literal::Literal;
use crate::statement::Statement;

#[derive(Clone, Debug)]
pub struct Callable {
	declaration: Statement,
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
	pub fn new(declaration: Statement) -> Callable {
		Callable { declaration }
	}
	
	pub fn arity(&self) -> usize {
		match &self.declaration {
			Statement::Function { parameters, .. } => parameters.len(),
			_ => 0,
		}
	}
	
	pub fn call(&self, interpreter: &mut Interpreter, arguments: Vec<Literal>) -> Literal {
		match &self.declaration {
			Statement::Function { name, parameters, body } => {
				let mut env = Environment::withEnclosing(interpreter.env.clone());
				for i in 0..parameters.len() {
					env.define(parameters.get(i).unwrap().lexeme.clone(), arguments.get(i).unwrap().clone());
				}
				interpreter.executeBlock(&body, env);
				Literal::Null
			},
			_ => Literal::Null,
		}
	}
}