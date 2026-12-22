use crate::error::{Result, SneikaError};
use crate::literal::Literal;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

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
	
	pub fn get(&self, name: &str) -> Result<Rc<Literal>> {
		if self.values.contains_key(name) {
			Ok(self.values.get(name).unwrap().clone())
		} else if let Some(enclosing) = &self.enclosing {
			return enclosing.borrow().get(name);
		} else {
			Err(SneikaError::Environment(format!("Undefined variable '{}'", name)))
		}
	}
	
	pub fn assign(&mut self, name: &str, value: Rc<Literal>) -> Result<()> {
		if self.values.contains_key(name) {
			self.values.insert(name.to_owned(), value);
			Ok(())
		} else if let Some(enclosing) = &mut self.enclosing {
			return enclosing.borrow_mut().assign(name, value);
		} else {
			Err(SneikaError::Environment(format!("Can't assign to undefined variable '{}'", name)))
		}
	}
}
