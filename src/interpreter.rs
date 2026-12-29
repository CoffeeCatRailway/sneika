use crate::callable::Callable;
use crate::environment::Environment;
use crate::error::{SneikaResult, SneikaError};
use crate::literal::Literal;
use crate::token::{Expression, Id, Statement, TokenType};
use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Deref;
use std::process::exit;
use std::rc::Rc;
use std::time::SystemTime;
use colored::Colorize;
use crate::resolver::Depth;

pub struct Interpreter {
	scopes: HashMap<Id, Depth>,
	globals: Rc<RefCell<Environment>>,
	environment: Rc<RefCell<Environment>>,
}

impl Interpreter {
	pub fn new() -> Interpreter {
		let globals = Rc::new(RefCell::new(Environment::new()));
		
		let defineNativeFunc = |name: &str, arity: usize, fun: fn(&Vec<Rc<Literal>>) -> Option<Rc<Literal>>| {
			let name = Rc::new(name.to_string());
			globals.borrow_mut().define(&name, Rc::new(Literal::Callable(Rc::new(Callable::NativeFunction {
				name: name.clone(),
				arity,
				fun
			}))))
		};
		
		defineNativeFunc("kloke", 0, |_| {
			let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap();
			Some(Rc::new(Literal::Float(now.as_secs_f64())))
		});
		defineNativeFunc("eksi", 1, |args| {
			match args[0].as_ref() {
				Literal::Integer(i) => exit(*i as i32),
				_ => {
					println!("{}", "Error: 'eksi' was passed a non-integer argument".red());
					None
				}
			}
		});
		defineNativeFunc("stine", 1, |args| {
			Some(Rc::new(Literal::String(Rc::new(format!("{}", args[0])))))
		});
		defineNativeFunc("intege", 1, |args| {
			match args[0].as_ref() {
				Literal::String(s) => Some(Rc::new(Literal::Integer(s.parse::<i64>().unwrap_or(0)))),
				Literal::Integer(i) => Some(Rc::new(Literal::Integer(*i))),
				Literal::Float(f) => Some(Rc::new(Literal::Integer(f.floor() as i64))),
				Literal::Boolean(b) => Some(Rc::new(Literal::Integer(if *b { 1 } else { 0 }))),
				_ => Some(Rc::new(Literal::Integer(0))),
			}
		});
		defineNativeFunc("desima", 1, |args| {
			match args[0].as_ref() {
				Literal::String(s) => Some(Rc::new(Literal::Float(s.parse::<f64>().unwrap_or(0.0)))),
				Literal::Integer(i) => Some(Rc::new(Literal::Float(*i as f64))),
				Literal::Float(f) => Some(Rc::new(Literal::Float(*f))),
				Literal::Boolean(b) => Some(Rc::new(Literal::Float(if *b { 1.0 } else { 0.0 }))),
				_ => Some(Rc::new(Literal::Float(0.0))),
			}
		});
		defineNativeFunc("smole", 2, |args| {
			let l = args[0].as_ref();
			let r = args[1].as_ref();
			match (l, r) {
				(Literal::Integer(l), Literal::Integer(r)) => Some(Rc::new(Literal::Integer(*l.min(r)))),
				(Literal::Integer(l), Literal::Float(r)) => Some(Rc::new(Literal::Float((*l as f64).min(*r)))),
				(Literal::Float(l), Literal::Integer(r)) => Some(Rc::new(Literal::Float(l.min(*r as f64)))),
				(Literal::Float(l), Literal::Float(r)) => Some(Rc::new(Literal::Float(l.min(*r)))),
				(_, _) => {
					println!("{}", "Error: 'smole' was passed a non-numerical argument".red());
					None
				},
			}
		});
		defineNativeFunc("biale", 2, |args| {
			let l = args[0].as_ref();
			let r = args[1].as_ref();
			match (l, r) {
				(Literal::Integer(l), Literal::Integer(r)) => Some(Rc::new(Literal::Integer(*l.max(r)))),
				(Literal::Integer(l), Literal::Float(r)) => Some(Rc::new(Literal::Float((*l as f64).max(*r)))),
				(Literal::Float(l), Literal::Integer(r)) => Some(Rc::new(Literal::Float(l.max(*r as f64)))),
				(Literal::Float(l), Literal::Float(r)) => Some(Rc::new(Literal::Float(l.max(*r)))),
				(_, _) => {
					println!("{}", "Error: 'biale' was passed a non-numerical argument".red());
					None
				},
			}
		});
		
		Interpreter {
			scopes: HashMap::new(),
			globals: globals.clone(),
			environment: globals,
		}
	}
	
	pub fn interpret(&mut self, statements: &Vec<Rc<Statement>>) -> SneikaResult<()>  {
		for statement in statements {
			self.execute(statement)?;
		}
		Ok(())
	}
	
	pub fn addScopes(&mut self, scopes: &HashMap<Id, Depth>) {
		scopes.iter().for_each(|(&name, &depth)| {
			self.scopes.insert(name, depth);
		})
	}
	
	fn evaluate(&mut self, expression: &Expression) -> SneikaResult<Rc<Literal>> {
		Ok(match expression {
			Expression::Assign { id, name, value } => {
				let value = self.evaluate(value)?;
				let depth = self.getLocalsDepth(id);
				if let Some(depth) = depth {
					self.environment.borrow_mut().assign(depth, &name.lexeme, value.clone())?;
				} else {
					self.globals.borrow_mut().assign(0, &name.lexeme, value.clone())?;
				}
				value
			},
			Expression::Binary { left, operator, right } => {
				let left = self.evaluate(left)?.as_ref().clone();
				let right = self.evaluate(right)?.as_ref().clone();
				
				Rc::new(match operator {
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
			Expression::Call { callee, arguments } => {
				let callee = self.evaluate(callee)?;
				
				return if let &Literal::Callable(ref callable) = &*callee {
					let arguments = arguments.iter()
						.map(|arg| self.evaluate(arg))
						.collect::<SneikaResult<Vec<_>>>()?;
					
					if callable.arity() != arguments.len() {
						Err(SneikaError::Interpreter(None, format!("Expected {} arguments but got {}.", callable.arity(), arguments.len())))
					} else {
						Ok(callable.call(self, &arguments)?)
					}
				} else {
					Err(SneikaError::Interpreter(None, "Can only call functions.".to_string()))
				}
			},
			Expression::Grouping(expression) => self.evaluate(expression)?,
			Expression::Literal(value) => value.clone(),
			Expression::Logical { left, operator, right } => {
				let left = self.evaluate(left)?;
				
				match left.deref() {
					Literal::Boolean(leftV) => {
						if *operator == TokenType::Or {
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
				match operator {
					TokenType::Minus => Rc::new(-(*right).clone()),
					TokenType::Not => Rc::new(!(*right).clone()),
					_ => Rc::new(Literal::Null),
				}
			},
			Expression::Variable { id, name } => {
				let depth = self.getLocalsDepth(id);
				if let Some(depth) = depth {
					self.environment.borrow().get(depth, &name.lexeme)?
				} else {
					self.globals.borrow().get(0, &name.lexeme)?
				}
			},
		})
	}
	
	fn execute(&mut self, statement: &Statement) -> SneikaResult<()> {
		match statement {
			Statement::Block(statements) => {
				self.executeStatements(statements, Rc::new(RefCell::new(Environment::withEnclosing(self.environment.clone()))))?;
			},
			Statement::Expression(expression) => { self.evaluate(expression)?; },
			Statement::Function { name, parameters, body } => {
				let function = Callable::Function { name: name.clone(), parameters: parameters.clone(), body: body.clone(), closure: self.environment.clone() };
				self.environment.borrow_mut().define(&name.lexeme, Rc::new(Literal::Callable(Rc::new(function))));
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
				self.environment.borrow_mut().define(&name.lexeme, value);
			},
			Statement::While { condition, body } => {
				while let Literal::Boolean(true) = *self.evaluate(condition)? {
					self.execute(body)?;
				}
			}
		}
		Ok(())
	}
	
	pub fn executeStatements(&mut self, statements: &Vec<Rc<Statement>>, environment: Rc<RefCell<Environment>>) -> SneikaResult<()> {
		let previous = self.environment.clone();
		self.environment = environment;
		
		for statement in statements {
			self.execute(statement).map_err(|e| {
				self.environment = previous.clone();
				e
			})?;
		}
		
		self.environment = previous;
		Ok(())
	}
	
	fn getLocalsDepth(&self, id: &Id) -> Option<Depth> {
		self.scopes.get(&id).copied()
	}
}
