use crate::environment::Environment;
use crate::error::{SneikaResult, SneikaError};
use crate::interpreter::Interpreter;
use crate::literal::Literal;
use crate::token::{Statement, Token};
use std::cell::RefCell;
use std::cmp::Ordering;
use std::fmt::Display;
use std::rc::Rc;
use colored::Colorize;

#[derive(Clone, Debug)]
pub enum Callable {
	NativeFunction { name: Rc<String>, arity: usize, fun: fn(&Vec<Rc<Literal>>) -> Option<Rc<Literal>> },
	Function { name: Rc<Token>, parameters: Rc<Vec<Rc<String>>>, body: Rc<Vec<Rc<Statement>>>, closure: Rc<RefCell<Environment>> },
}

impl Display for Callable {
	fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
		write!(f, "{}", format!("<fanke {}>", match self {
			Callable::NativeFunction { name, arity, .. } => {
				format!("{}({} parameters)", name.purple(), arity)
			},
			Callable::Function { name, parameters, .. } => {
				let parameters = parameters.iter().map(|s| (*(*s)).clone()).collect::<Vec<_>>().join(", ");
				format!("{}({})", name.lexeme.clone().yellow(), parameters.green())
			},
		}).green())
	}
}

impl PartialEq for Callable {
	fn eq(&self, other: &Self) -> bool {
		match (self, other) {
			(Callable::NativeFunction { name: nameA, .. }, Callable::NativeFunction { name: nameB, ..}) => nameA == nameB,
			(Callable::Function { name: nameA, .. }, Callable::Function { name: nameB, ..}) => nameA == nameB,
			_ => false,
		}
	}
}

impl PartialOrd for Callable {
	fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
		match (self, other) {
			(Callable::NativeFunction { arity: arityA, .. }, Callable::NativeFunction { arity: arityB, .. }) => arityA.partial_cmp(arityB),
			(Callable::NativeFunction { arity, .. }, Callable::Function { parameters, .. }) => arity.partial_cmp(&parameters.len()),
			(Callable::Function { parameters, .. }, Callable::NativeFunction { arity, .. }) => parameters.len().partial_cmp(&arity),
			(Callable::Function { parameters: parametersA, .. }, Callable::Function { parameters: parametersB, .. }) => parametersA.len().partial_cmp(&parametersB.len()),
			// (_, _) => None,
		}
	}
}

impl Callable {
	pub fn arity(&self) -> usize {
		match self {
			Callable::NativeFunction { arity, .. } => *arity,
			Callable::Function { parameters, .. } => parameters.len(),
		}
	}
	
	pub fn call(&self, interpreter: &mut Interpreter, arguments: &Vec<Rc<Literal>>) -> SneikaResult<Rc<Literal>> {
		match self {
			Callable::NativeFunction { fun, .. } => {
				let result = fun(arguments);
				match result {
					Some(l) => Ok(l.clone()),
					None => Ok(Rc::from(Literal::Null)),
				}
			},
			Callable::Function { parameters, body, closure, .. } => {
				let mut environment = Environment::withEnclosing(closure.clone());
				parameters.iter()
					.zip(arguments)
					.for_each(|(parameter, argument)| { environment.define(parameter, argument.clone())});
				
				let result = interpreter.executeStatements(body, Rc::new(RefCell::new(environment)));
				match result {
					Ok(()) => Ok(Rc::from(Literal::Null)),
					Err(SneikaError::Return(v)) => Ok(v),
					Err(e) => Err(e),
				}
			}
		}
	}
}
