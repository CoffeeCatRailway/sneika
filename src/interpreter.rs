use crate::environment::Environment;
use crate::error_handler;
use crate::expression::{Expression, ExpressionVisitor};
use crate::literal::Literal;
use crate::statement::{Statement, StatementVisitor};
use crate::token::TokenType;
use std::cell::RefCell;
use std::rc::Rc;
use crate::callable::Callable;

pub struct Interpreter {
	pub env: Rc<RefCell<Environment>>,
}

impl Interpreter {
	pub fn new() -> Interpreter {
		Interpreter {
			env: Rc::new(RefCell::new(Environment::new())),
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
	
	pub fn executeBlock(&mut self, statements: &Vec<Statement>, environment: Environment) {
		let previous = self.env.clone();
		
		self.env = Rc::new(RefCell::new(environment));
		for statement in statements {
			self.execute(statement);
		}
		self.env = previous;
	}
}

impl ExpressionVisitor<Literal> for Interpreter {
	fn visit(&mut self, expr: &Expression) -> Literal {
		match expr {
			Expression::Assign { name, value } => {
				let value = self.evaluate(value);
				match self.env.borrow_mut().assign(name, value.clone()) {
					Ok(_) => {},
					Err(e) => error_handler::error(name.line, name.lexeme.as_str(), e.as_str()),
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
			Expression::Call { callee, paren, arguments: callArguments } => {
				let callee = self.evaluate(callee);
				
				match callee {
					Literal::Callable(_) => {}
					_ => {
						error_handler::error(paren.line, paren.lexeme.as_str(), "Can only call functions.");
						return Literal::Null;
					},
				}
				
				let mut arguments = Vec::new();
				for argument in callArguments {
					arguments.push(self.evaluate(argument));
				}
				
				match callee {
					Literal::Callable(callable) => {
						if arguments.len() != callable.arity() {
							error_handler::error(paren.line, paren.lexeme.as_str(), format!("Expected {} arguments but got {}.", callable.arity(), arguments.len()).as_str());
							return Literal::Null;
						}
						
						callable.call(self, arguments)
					}
					_ => Literal::Null,
				}
			},
			Expression::Grouping(expression) => self.evaluate(expression),
			Expression::Literal(value) => value.clone(),
			Expression::Logical { left, operator, right } => {
				let left = self.evaluate(left);
				
				match left {
					Literal::Boolean(leftV) => {
						if operator.tokenType == TokenType::Or {
							if leftV { return left }
						} else {
							if !leftV { return left }
						}
					},
					_ => {},
				}
				
				self.evaluate(right)
			},
			Expression::Unary { operator, right } => {
				let right = self.evaluate(right);
				match operator.tokenType {
					TokenType::Minus => -right,
					TokenType::Not => !right,
					_ => Literal::Null,
				}
			},
			Expression::Variable(name) => match self.env.borrow().get(name) {
				Ok(value) => value.clone(),
				Err(e) => {
					error_handler::error(name.line, name.lexeme.as_str(), e.as_str());
					Literal::Null
				},
			},
		}
	}
}

impl StatementVisitor<()> for Interpreter {
	fn visit(&mut self, stmt: &Statement) {
		match stmt {
			Statement::Block(statements) => self.executeBlock(statements, Environment::withEnclosing(self.env.clone())),
			Statement::Expression(expression) => { self.evaluate(expression); },
			Statement::Function { name, parameters, body } => {
				let function = Callable::new(stmt.clone());
				self.env.borrow_mut().define(name.lexeme.clone(), Literal::Callable(Box::new(function)));
			}
			Statement::If { condition, thenBranch, elseBranch } => match self.evaluate(condition) {
				Literal::Boolean(true) => self.execute(thenBranch),
				Literal::Boolean(false) => if let Some(eb) = elseBranch {
					self.execute(eb)
				},
				_ => {},
			},
			Statement::Print(expression) => {
				let value = self.evaluate(expression);
				println!("{}", value);
			},
			Statement::Var { name, value } => {
				let value = match &*value {
					Expression::Literal(Literal::Null) => Literal::Null,
					_ => self.evaluate(value),
				};
				self.env.borrow_mut().define(name.lexeme.clone(), value);
			},
			Statement::While { condition, body } => {
				while let Literal::Boolean(true) = self.evaluate(condition) {
					self.execute(body);
				}
			}
		}
	}
}
