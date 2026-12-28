use std::iter::Peekable;
use crate::error::{SneikaResult, SneikaError};
use crate::literal::Literal;
use crate::token::{Expression, Id, Statement, Token, TokenType};
use std::rc::Rc;
use std::slice::Iter;
use std::sync::atomic::{AtomicU64, Ordering};
use colored::Colorize;
use crate::printDebug;

static EXPRESSION_ID: AtomicU64 = AtomicU64::new(0);

fn nextId() -> Id {
	EXPRESSION_ID.fetch_add(1, Ordering::Relaxed)
}

pub struct Parser<'a> {
	tokensIter: Peekable<Iter<'a, Token>>
}

impl<'a> Parser<'a> {
    pub fn new(tokens: &'a Vec<Token>) -> Parser<'a> {
        Parser {
			tokensIter: tokens.iter().peekable(),
		}
    }
	
	pub fn parse(&mut self) -> SneikaResult<Vec<Statement>> {
		let mut statements = Vec::new();
		while let Some(token) = self.tokensIter.peek() && token.tokenType != TokenType::EOF {
			statements.push(self.statement()?);
		}
		Ok(statements)
	}
	
	fn expression(&mut self) -> SneikaResult<Expression> {
		self.assignment()
	}
	
	fn statement(&mut self) -> SneikaResult<Statement> {
		printDebug!("{} {:?}", "> statement:".cyan(), self.tokensIter.peek());
		if let Some(token) = self.tokensIter.peek() {
			match &token.tokenType {
				TokenType::BraceOpen => self.block(),
				TokenType::If => self.ifStatement(),
				TokenType::Func => {
					self.tokensIter.next();
					self.function()
				},
				TokenType::For => self.forStatement(),
				TokenType::While => self.whileStatement(),
				TokenType::Print => self.printStatement(),
				TokenType::Return => self.returnStatement(),
				TokenType::Var => self.varDeclaration(),
				_ => self.expressionStatement(),
			}
		} else {
			unreachable!()
		}
	}
	
	fn forStatement(&mut self) -> SneikaResult<Statement> {
		self.consume(TokenType::For, "For loops begin with 'fo'")?;
		self.consume(TokenType::ParenOpen, "Expected '(' after for.")?;
		
		let initializer = if self.matches(&TokenType::Semicolon) {
			None
		} else if self.matches(&TokenType::Var) {
			Some(self.varDeclaration()?)
		} else {
			Some(self.expressionStatement()?)
		};
		
		let condition = if !self.matches(&TokenType::Semicolon) {
			self.expression()?
		} else {
			Expression::Literal(Rc::new(Literal::Boolean(true)))
		};
		self.consume(TokenType::Semicolon, "Expected ';' after for loop condition.")?;
		
		let increment = if !self.matches(&TokenType::ParenClose) {
			Some(self.expression()?)
		} else {
			None
		};
		self.consume(TokenType::ParenClose, "Expected ')' after for clauses.")?;
		
		let mut body = self.statement()?;
		
		if let Some(increment) = increment {
			body = Statement::Block(Rc::new(vec![body, Statement::Expression(Box::new(increment))]));
		}
		body = Statement::While { condition, body: Box::new(body) };
		
		if let Some(initializer) = initializer {
			body = Statement::Block(Rc::new(vec![initializer, body]));
		}
		
		printDebug!("{} {}", "> for:".cyan(), body);
		Ok(body)
	}
	
	fn ifStatement(&mut self) -> SneikaResult<Statement> {
		self.consume(TokenType::If, "If statement begins with 'ife'")?;
		self.consume(TokenType::ParenOpen, "Expected '(' after if.")?;
		
		let condition = self.expression()?;
		self.consume(TokenType::ParenClose, "Expected ')' after if condition.")?;
		
		let thenBranch = Box::new(self.statement()?);
		let  elseBranch = if self.matches(&TokenType::Else) {
			self.tokensIter.next();
			Some(Box::new(self.statement()?))
		} else {
			None
		};
		
		let statement = Statement::If { condition, thenBranch, elseBranch };
		printDebug!("{} {}", "> if:".cyan(), statement);
		Ok(statement)
	}
	
	fn printStatement(&mut self) -> SneikaResult<Statement> {
		self.consume(TokenType::Print, "Print statements begin with 'printe'")?;
		let expression = self.expression()?;
		
		self.consume(TokenType::Semicolon, "Expected ';' after print.")?;
		let statement = Statement::Print(expression);
		printDebug!("{} {}", "> print:".cyan(), statement);
		Ok(statement)
	}
	
	fn returnStatement(&mut self) -> SneikaResult<Statement> {
		let line = self.consume(TokenType::Return, "Return statements begin with 'return'")?.line;
		let value = if !self.matches(&TokenType::Semicolon) {
			Some(self.expression()?)
		} else {
			None
		};
		self.consume(TokenType::Semicolon, "Expected ';' after return value.")?;
		let statement = Statement::Return { line, value };
		printDebug!("{} {}", "> return:".cyan(), statement);
		Ok(statement)
	}
	
	fn varDeclaration(&mut self) -> SneikaResult<Statement> {
		let line = self.consume(TokenType::Var, "Var declarations begin with 'vare'")?.line;
		if let Some(token) = self.tokensIter.next() {
			match token.tokenType {
				TokenType::Identifier => {
					let value = if self.matches(&TokenType::Equal) {
						self.tokensIter.next();
						Some(self.expression()?)
					} else {
						None
					};
					self.consume(TokenType::Semicolon, "Expected ';' after expression")?;
					let statement = Statement::Var { name: token.clone(), value };
					printDebug!("{} {}", "> var:".cyan(), statement);
					Ok(statement)
				},
				_ => Err(SneikaError::Parser(Some(token.line), "Expected variable name after 'vare'".to_string()))
			}
		} else {
			Err(SneikaError::Parser(Some(line), "Expected variable name after 'vare'".to_string()))
		}
	}
	
	fn whileStatement(&mut self) -> SneikaResult<Statement> {
		self.consume(TokenType::While, "While loops begin with 'wale'")?;
		self.consume(TokenType::ParenOpen, "Expected '(' after while.")?;
		
		let condition = self.expression()?;
		self.consume(TokenType::ParenClose, "Expected ')' after while condition.")?;
		
		let body = Box::new(self.statement()?);
		let statement = Statement::While { condition, body };
		printDebug!("{} {}", "> while:".cyan(), statement);
		Ok(statement)
	}
	
	fn expressionStatement(&mut self) -> SneikaResult<Statement>  {
		let expression = self.expression()?;
		self.consume(TokenType::Semicolon, "Expected ';' after expression.")?;
		let statement = Statement::Expression(Box::new(expression));
		printDebug!("{} {}", "> expression:".cyan(), statement);
		Ok(statement)
	}
	
	fn function(&mut self) -> SneikaResult<Statement> {
		let name = self.consume(TokenType::Identifier, "Expected function name.")?.clone();
		self.consume(TokenType::ParenOpen, "Expected '(' after function.")?;
		
		let mut parameters = Vec::new();
		while !self.matches(&TokenType::ParenClose) {
			parameters.push(self.consume(TokenType::Identifier, "Expected parameter name.")?.lexeme.clone());
			if self.matches(&TokenType::Comma) {
				self.tokensIter.next();
			}
		}
		// if !self.matches(&TokenType::ParenClose) {
		// 	loop {
		// 		parameters.push(self.consume(TokenType::Identifier, "Expected parameter name.")?.lexeme.clone());
		//
		// 		if !self.matches(&TokenType::Comma) {
		// 			break;
		// 		}
		// 	}
		// }
		self.consume(TokenType::ParenClose, "Expected ')' after function parameters.")?;
		
		let body = if let Statement::Block(statements) = self.block()? { // todo: try self.statement()
			// println!("{:#?}", statements);
			statements
		} else {
			return Err(SneikaError::Parser(self.peekLine(), "Expected function body.".to_string()));
			// Rc::new(vec![self.statement()?])
		};
		let statement = Statement::Function { name: name.clone(), parameters: Rc::new(parameters), body };
		printDebug!("{} {}", "> function:".cyan(), statement);
		Ok(statement)
	}
	
	fn block(&mut self) -> SneikaResult<Statement> {
		self.consume(TokenType::BraceOpen, "Blocks begin with '{'")?;
		let mut statements = Vec::new();
		
		while !self.matches(&TokenType::BraceClose) {
			statements.push(self.statement()?);
		}
		
		self.consume(TokenType::BraceClose, "Expected '}' after block.")?;
		let statement = Statement::Block(Rc::new(statements));
		printDebug!("{} {}", "> block:".cyan(), statement);
		Ok(statement)
	}
	
	fn assignment(&mut self) -> SneikaResult<Expression> {
		let mut expression = self.or()?;
		
		if self.matches(&TokenType::Equal) {
			self.tokensIter.next();
			let value = self.assignment()?;
			
			match expression {
				Expression::Variable { name, .. } => expression = Expression::Assign {
					id: nextId(),
					name,
					value: Box::new(value),
				},
				_ => return Err(SneikaError::Parser(self.peekLine(), "Invalid assignment target".to_string())),
			}
		}
		printDebug!("{} {}", "> assignment:".blue(), expression);
		Ok(expression)
	}
	
	fn or(&mut self) -> SneikaResult<Expression> {
		let mut expression = self.and()?;
		
		while self.matches(&TokenType::Or) {
			// let operator = self.tokensIter.peek().unwrap().tokenType.clone();
			self.tokensIter.next();
			let right = self.and()?;
			expression = Expression::Logical {
				left: Box::new(expression),
				operator: TokenType::Or,
				right: Box::new(right)
			};
		}
		
		// printDebug!("{} {}", "> or:".blue(), expression);
		Ok(expression)
	}
	
	fn and(&mut self) -> SneikaResult<Expression> {
		let mut expression = self.equality()?;
		
		while self.matches(&TokenType::And) {
			// let operator = self.tokensIter.peek().unwrap().tokenType.clone();
			self.tokensIter.next();
			let right = self.equality()?;
			expression = Expression::Logical {
				left: Box::new(expression),
				operator: TokenType::And,
				right: Box::new(right)
			};
		}
		
		// printDebug!("{} {}", "> and:".blue(), expression);
		Ok(expression)
	}
	
	fn equality(&mut self) -> SneikaResult<Expression> {
		let mut expression = self.comparison()?;
		
		while self.matchesAny(&[TokenType::NotEqual, TokenType::EqualEqual]) {
			let operator = self.tokensIter.peek().unwrap().tokenType.clone();
			self.tokensIter.next();
			let right = self.comparison()?;
			expression = Expression::Binary { left: Box::new(expression), operator, right: Box::new(right) };
		}
		
		// printDebug!("{} {}", "> equality:".blue(), expression);
		Ok(expression)
	}
	
	fn comparison(&mut self) -> SneikaResult<Expression> {
		let mut expression = self.addition()?;
		
		while self.matchesAny(&[TokenType::Greater, TokenType::GreaterEqual, TokenType::Less, TokenType::LessEqual]) {
			let operator = self.tokensIter.peek().unwrap().tokenType.clone();
			self.tokensIter.next();
			let right = self.addition()?;
			expression = Expression::Binary { left: Box::new(expression), operator, right: Box::new(right) };
		}
		
		// printDebug!("{} {}", "> comparison:".blue(), expression);
		Ok(expression)
	}
	
	fn addition(&mut self) -> SneikaResult<Expression> {
		let mut expression = self.multiplication()?;
		
		while self.matchesAny(&[TokenType::Minus, TokenType::Plus]) {
			let operator = self.tokensIter.peek().unwrap().tokenType.clone();
			self.tokensIter.next();
			let right = self.multiplication()?;
			expression = Expression::Binary { left: Box::new(expression), operator, right: Box::new(right) };
		}
		
		// printDebug!("{} {}", "> addition:".blue(), expression);
		Ok(expression)
	}
	
	fn multiplication(&mut self) -> SneikaResult<Expression> {
		let mut expression = self.unary()?;
		
		while self.matchesAny(&[TokenType::Slash, TokenType::Star]) {
			let operator = self.tokensIter.peek().unwrap().tokenType.clone();
			self.tokensIter.next();
			let right = self.unary()?;
			expression = Expression::Binary { left: Box::new(expression), operator, right: Box::new(right) };
		}
		
		// printDebug!("{} {}", "> multiplication:".blue(), expression);
		Ok(expression)
	}
	
	fn unary(&mut self) -> SneikaResult<Expression> {
		while self.matchesAny(&[TokenType::Not, TokenType::Minus]) {
			let operator = self.tokensIter.peek().unwrap().tokenType.clone();
			self.tokensIter.next();
			let right = self.unary()?;
			
			let expression = Expression::Unary { operator, right: Box::new(right) };
			// printDebug!("{} {}", "> unary:".blue(), expression);
			return Ok(expression);
		}
		
		self.call()
	}
	
	fn call(&mut self) -> SneikaResult<Expression> {
		let mut expression = self.primary()?;
		
		loop {
			if self.matches(&TokenType::ParenOpen) {
				self.tokensIter.next();
				expression = self.finishCall(expression)?;
			} else {
				break;
			}
		}
		
		printDebug!("{} {}", "> call:".blue(), expression);
		Ok(expression)
	}
	
	fn finishCall(&mut self, callee: Expression) -> SneikaResult<Expression> {
		let mut arguments = Vec::new();
		if !self.matches(&TokenType::ParenClose) {
			// println!("{:#?}", self.tokensIter.peek());
			arguments.push(self.expression()?);
			// println!("{:#?}", self.tokensIter.peek());
			while self.matches(&TokenType::Comma) {
				// println!("{:#?}", self.tokensIter.next());
				self.tokensIter.next();
				arguments.push(self.expression()?);
			}
			// loop {
			// 	self.tokensIter.next();
			// 	arguments.push(self.expression()?);
			// 	if !self.matches(&TokenType::Comma) {
			// 		break;
			// 	}
			// }
		}
		// println!("{:#?}", self.tokensIter.peek());
		self.consume(TokenType::ParenClose, "Expected ')' after arguments.")?;
		
		let expression = Expression::Call { callee: Box::new(callee), arguments: Rc::new(arguments) };
		printDebug!("{} {}", "> finishCall:".blue(), expression);
		Ok(expression)
	}
	
	fn primary(&mut self) -> SneikaResult<Expression> {
		if let Some(token) = self.tokensIter.next() {
			let expression = match &token.tokenType {
				TokenType::False => Expression::Literal(Rc::new(Literal::Boolean(false))),
				TokenType::True => Expression::Literal(Rc::new(Literal::Boolean(true))),
				TokenType::Null => Expression::Literal(Rc::new(Literal::Null)),
				TokenType::Number(number) => Expression::Literal(number.clone()),
				TokenType::String(string) => Expression::Literal(string.clone()),
				TokenType::Identifier => Expression::Variable { id: nextId(), name: token.clone() },
				TokenType::ParenOpen => {
					let expression = self.expression()?;
					self.consume(TokenType::ParenClose, "Expected ')' after expression")?;
					Expression::Grouping(Box::new(expression))
				}
				_ => { return Err(SneikaError::Parser(Some(token.line), format!("Expected expression but got '{}'", token.lexeme))); },
			};
			printDebug!("{} {}", "> primary:".blue(), expression);
			Ok(expression)
		} else {
			Err(SneikaError::Parser(self.peekLine(), "Expected expression".to_string()))
		}
	}
	
	fn consume(&mut self, tokenType: TokenType, message: &str) -> SneikaResult<&Token> {
		if let Some(token) = self.tokensIter.next() {
			if token.tokenType == tokenType {
				printDebug!("{} {}", "> consume:".magenta(), token);
				Ok(token)
			} else {
				printDebug!("{} {}", "> consume:".magenta(), token);
				Err(SneikaError::Parser(Some(token.line), format!("{} Got '{}'", message, token.lexeme)))
			}
		} else {
			printDebug!("{}", "> consume:".magenta());
			Err(SneikaError::Parser(self.peekLine(), message.to_string()))
		}
	}
	
	fn matchesAny(&mut self, types: &[TokenType]) -> bool {
		self.tokensIter.peek().map(|t| types.contains(&t.tokenType)).unwrap_or(false)
	}
	
	fn matches(&mut self, tokenType: &TokenType) -> bool {
		self.tokensIter.peek().map(|t| *tokenType == t.tokenType).unwrap_or(false)
	}
	
	fn peekLine(&mut self) -> Option<usize> {
		self.tokensIter.peek().map(|t| t.line)
	}
	
	// fn matchToken(&mut self, types: &[TokenType]) -> bool {
	// 	for tokenType in types {
	// 		if self.check(tokenType.clone()) {
	// 			self.advance();
	// 			return true;
	// 		}
	// 	}
	// 	false
	// }
	//
	// fn check(&self, tokenType: TokenType) -> bool {
	// 	if self.isAtEnd() {
	// 		return false;
	// 	}
	// 	self.peek().tokenType == tokenType
	// }
	//
	// fn advance(&mut self) -> &Token {
	// 	if !self.isAtEnd() {
	// 		self.current += 1;
	// 	}
	// 	self.previous()
	// }
	//
	// fn isAtEnd(&self) -> bool {
	// 	self.peek().tokenType == TokenType::EOF
	// }
	//
	// fn peek(&self) -> &Token {
	// 	&self.tokens[self.current]
	// }
	//
	// fn previous(&self) -> &Token {
	// 	&self.tokens[self.current - 1]
	// }
	//
	// fn synchronize(&mut self) {
	// 	self.advance();
	//
	// 	while !self.isAtEnd() {
	// 		if self.previous().tokenType == TokenType::Semicolon {
	// 			return;
	// 		}
	//
	// 		match self.peek().tokenType {
	// 			TokenType::If | TokenType::Else | TokenType::IfEnd |
	// 			TokenType::Func | TokenType::FuncEnd |
	// 			TokenType::For | TokenType::ForEnd |
	// 			TokenType::While | TokenType::WhileEnd |
	// 			TokenType::Print | TokenType::Return | TokenType::Var => return,
	// 			_ => {},
	// 		}
	//
	// 		self.advance();
	// 	}
	// }
}

// impl<'a> Iterator for Parser<'a> {
// 	type Item = SneikaResult<Statement>;
//
// 	fn next(&mut self) -> Option<Self::Item> {
// 		match self.tokensIter.peek() {
// 			None | Some(Token { tokenType: TokenType::EOF, .. }) => None,
// 			_ => Some(self.statement()),
// 		}
// 	}
// }
