use crate::environment::Environment;
use crate::error::{SneikaResult, SneikaError};
use crate::interpreter::Interpreter;
use crate::literal::Literal;
use crate::token::{Statement, Token};
use std::cell::RefCell;
use std::cmp::Ordering;
use std::fmt::Display;
use std::process::exit;
use std::rc::Rc;
use std::time::SystemTime;
use colored::Colorize;

#[derive(Clone, Debug)]
pub enum Callable {
	// native
	NativeClock,
	NativeExit(i64),
	// dynamic
	Function { name: Token, parameters: Rc<Vec<String>>, body: Rc<Vec<Statement>>, closure: Rc<RefCell<Environment>> },
}

impl Display for Callable {
	fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::fmt::Result {
		write!(fmt, "<fanke {}>", match self {
			Callable::NativeClock => "native_kloke".purple().to_string(),
			Callable::NativeExit(_) => "native_eksite(kode)".purple().to_string(),
			Callable::Function { name, parameters, .. } => {
				let parameters = parameters.join(", ");
				format!("{}({})", name.lexeme.clone().yellow(), parameters.green())
			},
		})
	}
}

impl PartialEq for Callable {
	fn eq(&self, other: &Self) -> bool {
		match (self, other) {
			(Callable::NativeClock, Callable::NativeClock) => true,
			(Callable::NativeExit(codeA), Callable::NativeExit(codeB)) => codeA == codeB,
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
			Callable::NativeClock => 0,
			Callable::NativeExit(_) => 1,
			Callable::Function { parameters, .. } => parameters.len(),
		}
	}
	
	pub fn call(&self, interpreter: &mut Interpreter, arguments: &Vec<Rc<Literal>>) -> SneikaResult<Rc<Literal>> {
		match self {
			Callable::NativeClock => {
				let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap();
				Ok(Rc::new(Literal::Float(now.as_secs_f64())))
			},
			Callable::NativeExit(code) => {
				exit(*code as i32);
			}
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
