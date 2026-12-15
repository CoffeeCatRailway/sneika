use crate::expression::{Expression, ExpressionVisitor};
use crate::statement::{Statement, StatementVisitor};
use crate::token::{Literal, TokenType};

pub struct Interpreter {}

impl Interpreter {
	// pub fn interpret(&self, expression: &Expression) {
	// 	let value = self.evaluate(expression);
	// 	println!("{}", value);
	// }
	pub fn interpret(&self, statements: &Vec<Statement>) {
		for statement in statements {
			self.execute(statement);
		}
	}
	
	fn evaluate(&self, expression: &Expression) -> Literal {
		expression.accept(self).clone()
	}
	
	fn execute(&self, statement: &Statement) {
		statement.accept(self);
	}
}

impl ExpressionVisitor<Literal> for Interpreter {
	fn visit(&self, expr: &Expression) -> Literal {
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
			Expression::Grouping(expression) => self.evaluate(expression),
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

impl StatementVisitor<()> for Interpreter {
	fn visit(&self, stmt: &Statement) -> () {
		match stmt {
			Statement::Expression(expression) => { self.evaluate(expression); },
			Statement::Print(expression) => {
				let value = self.evaluate(expression);
				println!("{}", value);
			},
		}
		()
	}
}
