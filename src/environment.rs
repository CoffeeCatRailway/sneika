use crate::error::{SneikaResult, SneikaError};
use crate::literal::Literal;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use crate::resolver::Depth;

#[derive(Debug)]
pub struct Environment {
    enclosing: Option<Rc<RefCell<Environment>>>,
	values: HashMap<String, Rc<Literal>>,
}

impl Environment {
	pub fn new() -> Environment {
		Environment {
			enclosing: None,
			values: HashMap::new(),
		}
	}
	
	pub fn withEnclosing(enclosing: Rc<RefCell<Environment>>) -> Environment {
		Environment {
			enclosing: Some(enclosing),
			values: HashMap::new(),
		}
	}
	
	pub fn define(&mut self, name: &str, value: Rc<Literal>) {
		self.values.insert(name.to_owned(), value);
	}
	
	pub fn get(&self, depth: Depth, name: &str) -> SneikaResult<Rc<Literal>> {
		if depth == 0 {
			self.getHere(name)
		} else {
			match &self.enclosing {
				Some(enclosing) => enclosing.borrow().get(depth - 1, name),
				None => Err(SneikaError::Environment("No enclosing environment found".to_string()))
			}
		}
	}
	
	fn getHere(&self, name: &str) -> SneikaResult<Rc<Literal>> {
		if let Some(value) = self.values.get(name) {
			Ok(value.clone())
		} else {
			Err(SneikaError::Environment(format!("Undefined variable '{}'", name)))
		}
	}
	
	pub fn assign(&mut self, depth: Depth, name: &str, value: Rc<Literal>) -> SneikaResult<()> {
		println!("{} {}", depth, name);
		if depth == 0 {
			self.assignHere(name, value)
		} else {
			match &self.enclosing {
				Some(enclosing) => enclosing.borrow_mut().assign(depth - 1, name, value),
				None => Err(SneikaError::Environment("No enclosing environment found".to_string())),
			}
		}
	}
	
	fn assignHere(&mut self, name: &str, value: Rc<Literal>) -> SneikaResult<()> {
		if self.values.contains_key(name) {
			self.values.insert(name.to_owned(), value);
			Ok(())
		} else {
			Err(SneikaError::Environment(format!("Can't assign to undefined variable '{}'", name)))
		}
	}
}
