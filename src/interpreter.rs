use std::any::Any;
use std::ops::Deref;
use crate::container::{AnyContainer, DebugAny};
use crate::errorToken;
use crate::expression::{Expression, Visitor};
use crate::token::TokenType;

pub struct Interpreter {}

impl Interpreter {
	pub fn interpret(&self, expression: &Expression) {
		let value = self.evaluate(expression);
		println!("{:?}", value);
		println!("{:?}", value.as_any()..is::<&'static str>());
	}
	
	fn evaluate(&self, expression: &Expression) -> AnyContainer {
		expression.accept(self).clone()
	}
	
	fn isTruthy(&self, container: &AnyContainer) -> bool {
		if container.is_empty() {
			return false;
		}
		if let Some(b) = container.get::<bool>() {
			return *b;
		}
		true
	}
}

impl Visitor<AnyContainer> for Interpreter {
	fn visitExpr(&self, expr: &Expression) -> AnyContainer {
		match expr {
			Expression::Binary { left, operator, right } => {
				let left = self.evaluate(left);
				let right = self.evaluate(right);
				
				match operator.tokenType {
					TokenType::Minus => {
						if let Some(l) = left.get::<f64>() && let Some(r) = right.get::<f64>() {
							return AnyContainer::new(*l - *r);
						} else if let Some(l) = left.get::<f64>() && let Some(r) = right.get::<i64>() {
							return AnyContainer::new(*l - (*r as f64));
						} else if let Some(l) = left.get::<i64>() && let Some(r) = right.get::<f64>() {
							return AnyContainer::new((*l as f64) - *r);
						} else if let Some(l) = left.get::<i64>() && let Some(r) = right.get::<i64>() {
							return AnyContainer::new(*l - *r);
						}
					},
					TokenType::Slash => {
						if let Some(l) = left.get::<f64>() && let Some(r) = right.get::<f64>() {
							return AnyContainer::new(*l / *r);
						} else if let Some(l) = left.get::<f64>() && let Some(r) = right.get::<i64>() {
							return AnyContainer::new(*l / (*r as f64));
						} else if let Some(l) = left.get::<i64>() && let Some(r) = right.get::<f64>() {
							return AnyContainer::new((*l as f64) / *r);
						} else if let Some(l) = left.get::<i64>() && let Some(r) = right.get::<i64>() {
							return AnyContainer::new(*l / *r);
						}
					},
					TokenType::Star => {
						if let Some(l) = left.get::<f64>() && let Some(r) = right.get::<f64>() {
							return AnyContainer::new(*l * *r);
						} else if let Some(l) = left.get::<f64>() && let Some(r) = right.get::<i64>() {
							return AnyContainer::new(*l * (*r as f64));
						} else if let Some(l) = left.get::<i64>() && let Some(r) = right.get::<f64>() {
							return AnyContainer::new((*l as f64) * r);
						} else if let Some(l) = left.get::<i64>() && let Some(r) = right.get::<i64>() {
							return AnyContainer::new(*l * *r);
						}
					},
					TokenType::Plus => {
						if let Some(l) = left.get::<String>() && let Some(r) = right.get::<String>() {
							return AnyContainer::new(format!("{}{}", l, r));
						} else if let Some(l) = left.get::<f64>() && let Some(r) = right.get::<f64>() {
							return AnyContainer::new(*l + *r);
						} else if let Some(l) = left.get::<f64>() && let Some(r) = right.get::<i64>() {
							return AnyContainer::new(*l + (*r as f64));
						} else if let Some(l) = left.get::<i64>() && let Some(r) = right.get::<f64>() {
							return AnyContainer::new((*l as f64) + *r);
						} else if let Some(l) = left.get::<i64>() && let Some(r) = right.get::<i64>() {
							return AnyContainer::new(*l + *r);
						}
						errorToken(operator, "Must be two numbers or two strings to add.")
					},
					TokenType::Greater => {
						if let Some(l) = left.get::<f64>() && let Some(r) = right.get::<f64>() {
							return AnyContainer::new(*l > *r);
						} else if let Some(l) = left.get::<f64>() && let Some(r) = right.get::<i64>() {
							return AnyContainer::new(*l > (*r as f64));
						} else if let Some(l) = left.get::<i64>() && let Some(r) = right.get::<f64>() {
							return AnyContainer::new((*l as f64) > *r);
						} else if let Some(l) = left.get::<i64>() && let Some(r) = right.get::<i64>() {
							return AnyContainer::new(*l > *r);
						}
					},
					TokenType::GreaterEqual => {
						if let Some(l) = left.get::<f64>() && let Some(r) = right.get::<f64>() {
							return AnyContainer::new(*l >= *r);
						} else if let Some(l) = left.get::<f64>() && let Some(r) = right.get::<i64>() {
							return AnyContainer::new(*l >= (*r as f64));
						} else if let Some(l) = left.get::<i64>() && let Some(r) = right.get::<f64>() {
							return AnyContainer::new((*l as f64) >= *r);
						} else if let Some(l) = left.get::<i64>() && let Some(r) = right.get::<i64>() {
							return AnyContainer::new(*l >= *r);
						}
					},
					TokenType::Less => {
						if let Some(l) = left.get::<f64>() && let Some(r) = right.get::<f64>() {
							return AnyContainer::new(*l < *r);
						} else if let Some(l) = left.get::<f64>() && let Some(r) = right.get::<i64>() {
							return AnyContainer::new(*l < (*r as f64));
						} else if let Some(l) = left.get::<i64>() && let Some(r) = right.get::<f64>() {
							return AnyContainer::new((*l as f64) < *r);
						} else if let Some(l) = left.get::<i64>() && let Some(r) = right.get::<i64>() {
							return AnyContainer::new(*l < *r);
						}
					},
					TokenType::LessEqual => {
						if let Some(l) = left.get::<f64>() && let Some(r) = right.get::<f64>() {
							return AnyContainer::new(*l <= *r);
						} else if let Some(l) = left.get::<f64>() && let Some(r) = right.get::<i64>() {
							return AnyContainer::new(*l <= (*r as f64));
						} else if let Some(l) = left.get::<i64>() && let Some(r) = right.get::<f64>() {
							return AnyContainer::new((*l as f64) <= *r);
						} else if let Some(l) = left.get::<i64>() && let Some(r) = right.get::<i64>() {
							return AnyContainer::new(*l <= *r);
						}
					},
					TokenType::NotEqual => return AnyContainer::new(left != right),
					TokenType::EqualEqual => return AnyContainer::new(left == right),
					_ => {},
				}
				
				AnyContainer::empty()
			},
			Expression::Grouping { expression } => self.evaluate(expression),
			Expression::Literal { value } => value.clone(),
			Expression::Unary { operator, right } => {
				let right = self.evaluate(right);
				match operator.tokenType {
					TokenType::Minus => {
						if let Some(n) = right.get::<f64>() {
							return AnyContainer::new(-n);
						} else if let Some(n) = right.get::<i64>() {
							return AnyContainer::new(-n);
						}
						AnyContainer::empty()
					},
					TokenType::Not => AnyContainer::new(!self.isTruthy(&right)),
					_ => AnyContainer::empty(),
				}
			},
		}
	}
}
