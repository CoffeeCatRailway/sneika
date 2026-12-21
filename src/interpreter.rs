use crate::SneikaError;
use crate::callable::Callable;
use crate::environment::Environment;
use crate::literal::Literal;
use crate::token::{Expression, Statement, TokenType};
use std::cell::RefCell;
use std::rc::Rc;

pub struct Interpreter {
	pub env: Rc<RefCell<Environment>>,
}

impl Interpreter {
	pub fn new() -> Interpreter {
		Interpreter {
			env: Rc::new(RefCell::new(Environment::new())),
		}
	}
	
	pub fn interpret(&mut self, statements: &Vec<Statement>) -> Result<(), SneikaError>  {
		for statement in statements {
			// println!("interpret > {:?}", statement);
			if let Some(_) = self.execute(statement)? {
				break;
			}
		}
		Ok(())
	}
	
	fn evaluate(&mut self, expression: &Expression) -> Result<Literal, SneikaError> {
		Ok(match expression {
			Expression::Assign { name, value } => {
				let value = self.evaluate(value)?;
				self.env.borrow_mut().assign(name, value.clone())?;
				value
			},
			Expression::Binary { left, operator, right } => {
				let left = self.evaluate(left)?;
				let right = self.evaluate(right)?;
				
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
				let callee = self.evaluate(callee)?;
				
				match callee {
					Literal::Callable(_) => {}
					_ => return Err(SneikaError::withToken(paren, "Can only call functions.")),
				}
				
				let mut arguments = Vec::new();
				for argument in callArguments {
					arguments.push(self.evaluate(argument)?);
				}
				
				match callee {
					Literal::Callable(callable) => {
						if arguments.len() != callable.arity() {
							return Err(SneikaError::withToken(paren, format!("Expected {} arguments but got {}.", callable.arity(), arguments.len()).as_str()));
						}
						
						callable.call(self, arguments)?
					}
					_ => Literal::Null,
				}
			},
			Expression::Grouping(expression) => self.evaluate(expression)?,
			Expression::Literal(value) => value.clone(),
			Expression::Logical { left, operator, right } => {
				let left = self.evaluate(left)?;
				
				match left {
					Literal::Boolean(leftV) => {
						if operator.tokenType == TokenType::Or {
							if leftV { return Ok(left) }
						} else {
							if !leftV { return Ok(left) }
						}
					},
					_ => {},
				}
				
				self.evaluate(right)?
			},
			Expression::Unary { operator, right } => {
				let right = self.evaluate(right)?;
				match operator.tokenType {
					TokenType::Minus => -right,
					TokenType::Not => !right,
					_ => Literal::Null,
				}
			},
			Expression::Variable(name) => self.env.borrow().get(name)?,
		})
	}
	
	fn execute(&mut self, statement: &Statement) -> Result<Option<Literal>, SneikaError> {
		match statement {
			Statement::Block(statements) => {
				// println!("block > {:?}", statement);
				self.executeBlock(statements, Environment::withEnclosing(self.env.clone()))?;
			},
			Statement::Expression(expression) => { self.evaluate(expression)?; },
			Statement::Function { name, parameters, body } => {
				let function = Callable::Function { name: name.clone(), parameters: parameters.clone(), body: body.clone() };
				self.env.borrow_mut().define(name.lexeme.clone(), Literal::Callable(Box::new(function)));
			},
			Statement::If { condition, thenBranch, elseBranch } => match self.evaluate(condition)? {
				Literal::Boolean(true) => { self.execute(thenBranch)?; },
				Literal::Boolean(false) => if let Some(eb) = elseBranch {
					self.execute(eb)?;
				},
				_ => {},
			},
			Statement::Print(expression) => {
				let value = self.evaluate(expression)?;
				println!("{}", value);
			},
			Statement::Return { value, .. } => {
				let value = match value {
					Some(value) => Some(self.evaluate(value)?),
					None => None,
				};
				return Ok(value)
			},
			Statement::Var { name, value } => {
				let value = match &*value {
					Expression::Literal(Literal::Null) => Literal::Null,
					_ => self.evaluate(value)?,
				};
				self.env.borrow_mut().define(name.lexeme.clone(), value);
			},
			Statement::While { condition, body } => {
				while let Literal::Boolean(true) = self.evaluate(condition)? {
					self.execute(body)?;
				}
			}
		}
		Ok(None)
	}
	
	pub fn executeBlock(&mut self, statements: &Vec<Statement>, environment: Environment) -> Result<Option<Literal>, SneikaError> {
		let previous = self.env.clone();
		
		self.env = Rc::new(RefCell::new(environment));
		let mut i = 0;
		// println!("executeBlock > {:?}", statements);
		for statement in statements {
			println!("executeBlock > {:?}", statement);
			println!("> {}", i);
			if let Some(ret) = self.execute(statement)? {
				self.env = previous;
				// println!("executeBlock return > {:?}", ret);
				return Ok(Some(ret));
			}
			i += 1;
		}
		self.env = previous;
		Ok(None)
	}
}
