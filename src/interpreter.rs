use crate::callable::Callable;
use crate::environment::Environment;
use crate::error::{Result, SneikaError};
use crate::literal::Literal;
use crate::token::{Expression, Statement, TokenType};
use std::cell::RefCell;
use std::ops::Deref;
use std::rc::Rc;

pub struct Interpreter {
	pub globals: Rc<RefCell<Environment>>,
	pub env: Rc<RefCell<Environment>>,
}

impl Interpreter {
	pub fn new() -> Interpreter {
		let globals = Rc::new(RefCell::new(Environment::new()));
		globals.borrow_mut().define("kloke", Rc::new(Literal::Callable(Box::new(Callable::NativeClock))));
		globals.borrow_mut().define("eksite", Rc::new(Literal::Callable(Box::new(Callable::NativeExit(0))))); // todo: exit code
		Interpreter {
			globals: globals.clone(),
			env: globals,
		}
	}
	
	pub fn interpret(&mut self, statements: &Vec<Statement>) -> Result<()>  {
		for statement in statements {
			// println!("interpret > {:?}\n", statement);
			self.execute(statement)?;
		}
		Ok(())
	}
	
	fn evaluate(&mut self, expression: &Expression) -> Result<Rc<Literal>> {
		Ok(match expression {
			Expression::Assign { name, value } => {
				let value = self.evaluate(value)?;
				self.env.borrow_mut().assign(&name.lexeme, value.clone())?;
				value
			},
			Expression::Binary { left, operator, right } => {
				let left = self.evaluate(left)?.as_ref().clone();
				let right = self.evaluate(right)?.as_ref().clone();
				
				Rc::new(match operator.tokenType {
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
				})
			},
			Expression::Call { callee, paren, arguments } => {
				let callee = self.evaluate(callee)?;
				
				return if let &Literal::Callable(ref callable) = &*callee {
					let arguments = arguments.iter()
						.map(|arg| self.evaluate(arg))
						.collect::<Result<Vec<_>>>()?;
					
					if callable.arity() != arguments.len() {
						Err(SneikaError::Interpreter(paren.line, format!("Expected {} arguments but got {}.", callable.arity(), arguments.len())))
					} else {
						Ok(callable.call(self, &arguments)?)
					}
				} else {
					Err(SneikaError::Interpreter(paren.line, "Can only call functions.".to_string()))
				}
			},
			Expression::Grouping(expression) => self.evaluate(expression)?,
			Expression::Literal(value) => value.clone(),
			Expression::Logical { left, operator, right } => {
				let left = self.evaluate(left)?;
				
				match left.deref() {
					Literal::Boolean(leftV) => {
						if operator.tokenType == TokenType::Or {
							if *leftV { return Ok(left) }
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
					TokenType::Minus => Rc::new(-(*right).clone()),
					TokenType::Not => Rc::new(!(*right).clone()),
					_ => Rc::new(Literal::Null),
				}
			},
			Expression::Variable(name) => self.env.borrow().get(&name.lexeme)?,
		})
	}
	
	fn execute(&mut self, statement: &Statement) -> Result<()> {
		match statement {
			Statement::Block(statements) => {
				// println!("block > {:?}", statement);
				self.executeBlock(statements, Rc::new(RefCell::new(Environment::withEnclosing(self.env.clone()))))?;
			},
			Statement::Expression(expression) => { self.evaluate(expression)?; },
			Statement::Function { name, parameters, body } => {
				let function = Callable::Function { name: name.clone(), parameters: parameters.clone(), body: body.clone() };
				self.env.borrow_mut().define(&name.lexeme, Rc::new(Literal::Callable(Box::new(function))));
			},
			Statement::If { condition, thenBranch, elseBranch } => match self.evaluate(condition)?.as_ref() {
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
					Some(value) => self.evaluate(value)?,
					None => Rc::new(Literal::Null),
				};
				return Err(SneikaError::Return(value))
			},
			Statement::Var { name, value } => {
				let value = match value {
					Some(value) => self.evaluate(value)?,
					None => Rc::new(Literal::Null),
				};
				self.env.borrow_mut().define(&name.lexeme, value);
			},
			Statement::While { condition, body } => {
				while let Literal::Boolean(true) = *self.evaluate(condition)? {
					self.execute(body)?;
				}
			}
		}
		Ok(())
	}
	
	pub fn executeBlock(&mut self, statements: &Vec<Statement>, environment: Rc<RefCell<Environment>>) -> Result<()> {
		let previous = self.env.clone();
		self.env = environment;
		
		// let mut i = 0;
		// println!("executeBlock > {:?}", statements);
		for statement in statements {
			// println!("executeBlock > {:?}\n", statement);
			// println!("> {}", i);
			self.execute(statement).map_err(|e| {
				self.env = previous.clone();
				// println!("executeBlock return > {:?}", ret);
				e
			})?;
			// i += 1;
		}
		
		self.env = previous;
		Ok(())
	}
}
