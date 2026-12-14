use crate::expression::{Expression, Visitor};
use crate::token::{Literal, TokenType};

pub struct Interpreter {}

impl Interpreter {
	pub fn interpret(&self, expression: &Expression) {
		let value = self.evaluate(expression);
		println!("{}", value);
	}
	
	fn evaluate(&self, expression: &Expression) -> Literal {
		expression.accept(self).clone()
	}
}

impl Visitor<Literal> for Interpreter {
	fn visitExpr(&self, expr: &Expression) -> Literal {
		match expr {
			Expression::Binary { left, operator, right } => {
				let left = self.evaluate(left);
				let right = self.evaluate(right);
				
				match operator.tokenType {
					TokenType::Minus => left - right,
					TokenType::Slash => left / right,
					TokenType::Star => left * right,
					TokenType::Plus => left + right,
					TokenType::Greater => Literal::Boolean(left > right),
					TokenType::GreaterEqual => Literal::Boolean(left >= right),
					TokenType::Less => Literal::Boolean(left < right),
					TokenType::LessEqual => Literal::Boolean(left <= right),
					TokenType::NotEqual => Literal::Boolean(left != right),
					TokenType::EqualEqual => Literal::Boolean(left == right),
					_ => Literal::Null,
				}
			},
			Expression::Grouping { expression } => self.evaluate(expression),
			Expression::Literal(value) => value.clone(),
			Expression::Unary { operator, right } => {
				let right = self.evaluate(right);
				match operator.tokenType {
					TokenType::Minus => -right,
					TokenType::Not => !right,
					_ => Literal::Null,
				}
			},
		}
	}
}
