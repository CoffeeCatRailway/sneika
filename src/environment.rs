use crate::literal::Literal;
use crate::token::Token;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub struct Environment {
	enclosing: Option<Rc<RefCell<Environment>>>,
	values: HashMap<String, Literal>,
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
	
	pub fn define(&mut self, name: String, value: Literal) {
		self.values.insert(name, value);
	}
	
	pub fn get(&self, name: &Token) -> Result<Literal, String> {
		if self.values.contains_key(&name.lexeme) {
			return Ok(self.values.get(&name.lexeme).unwrap().clone());
		}
		
		if let Some(enclosing) = &self.enclosing {
			return enclosing.borrow().get(name);
		}
		
		Err(format!("Undefined variable '{}'", name.lexeme))
	}
	
	pub fn assign(&mut self, name: &Token, value: Literal) -> Result<(), String> {
		if self.values.contains_key(&name.lexeme) {
			self.values.insert(name.lexeme.clone(), value);
			return Ok(());
		}
		
		if let Some(enclosing) = &mut self.enclosing {
			return enclosing.borrow_mut().assign(name, value);
		}
		
		Err(format!("Undefined variable '{}'", name.lexeme))
	}
}
