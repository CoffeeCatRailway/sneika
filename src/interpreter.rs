use crate::environment::Environment;
use crate::{errorGeneric, errorRuntime};
use crate::expression::{Expression, ExpressionVisitor};
use crate::statement::{Statement, StatementVisitor};
use crate::token::{Literal, TokenType};

pub struct Interpreter {
	env: Environment,
}

impl Interpreter {
	pub fn new() -> Interpreter {
		Interpreter {
			env: Environment::new(),
		}
	}
	
	pub fn interpret(&mut self, statements: &Vec<Statement>) {
		for statement in statements {
			self.execute(statement);
		}
	}
	
	fn evaluate(&mut self, expression: &Expression) -> Literal {
		expression.accept(self).clone()
	}
	
	fn execute(&mut self, statement: &Statement) {
		statement.accept(self);
	}
}

impl ExpressionVisitor<Literal> for Interpreter {
	fn visit(&mut self, expr: &Expression) -> Literal {
		match expr {
			Expression::Assign { name, value } => {
				let value = self.evaluate(value);
				match self.env.assign(name, value.clone()) {
					Ok(_) => {},
					Err(e) => errorRuntime(e.as_str()),
				}
				value
			},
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
			Expression::Variable(name) => match self.env.get(name) {
				Ok(value) => value.clone(),
				Err(e) => {
					errorGeneric(name.line, e.as_str());
					Literal::Null
				},
			},
		}
	}
}

impl StatementVisitor<()> for Interpreter {
	fn visit(&mut self, stmt: &Statement) -> () {
		match stmt {
			Statement::Expression(expression) => { self.evaluate(expression); },
			Statement::Print(expression) => {
				let value = self.evaluate(expression);
				println!("{}", value);
			},
			Statement::Var { name, value } => {
				let value = match &**value {
					Expression::Literal(Literal::Null) => Literal::Null,
					_ => self.evaluate(value),
				};
				self.env.define(name.lexeme.clone(), value);
			},
		}
		()
	}
}
