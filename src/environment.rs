use std::collections::HashMap;
use crate::token::{Literal, Token};

pub struct Environment {
	values: HashMap<String, Literal>,
}

impl Environment {
	pub fn new() -> Environment {
		Environment {
			values: HashMap::new(),
		}
	}
	
	pub fn define(&mut self, name: String, value: Literal) {
		self.values.insert(name, value);
	}
	
	pub fn get(&self, name: &Token) -> Result<&Literal, String> {
		if self.values.contains_key(&name.lexeme) {
			return Ok(self.values.get(&name.lexeme).unwrap());
		}
		
		Err(format!("Undefined variable '{}'", name.lexeme))
	}
	
	pub fn assign(&mut self, name: &Token, value: Literal) -> Result<(), String> {
		if self.values.contains_key(&name.lexeme) {
			self.values.insert(name.lexeme.clone(), value);
			return Ok(());
		}
		
		Err(format!("Undefined variable '{}'", name.lexeme))
	}
}
