use crate::{errorToken, report};
use crate::expression::Expression;
use crate::statement::Statement;
use crate::token::{Literal, Token, TokenType};

struct ParseError(Token, String);

pub struct Parser {
	tokens: Vec<Token>,
    current: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Parser {
        Parser {
			tokens,
			current: 0
		}
    }
	
	pub fn parse(&mut self) -> Vec<Statement> {
		let mut statements = Vec::new();
		while !self.isAtEnd() {
			match self.declaration() {
				Ok(stmt) => statements.push(stmt),
				Err(e) => {
					errorToken(&e.0, e.1.as_str());
					break;
				},
			}
		}
		statements
	}
	
	fn expression(&mut self) -> Result<Expression, ParseError> {
		self.assignment()
	}
	
	fn declaration(&mut self) -> Result<Statement, ParseError> {
		if self.matchToken(&[TokenType::Var]) {
			return self.varDeclaration();
		}
		
		self.statement()
		
		// This is meant to called if an error occurs?
		// self.synchronize()
	}
	
	fn statement(&mut self) -> Result<Statement, ParseError> {
		if self.matchToken(&[TokenType::If]) {
			return self.ifStatement();
		}
		if self.matchToken(&[TokenType::Print]) {
			return self.printStatement();
		}
		if self.matchToken(&[TokenType::BraceOpen]) {
			return match self.block() {
				Ok(v) => Ok(Statement::Block(v)),
				Err(e) => Err(e),
			};
		}
		
		self.expressionStatement()
	}
	
	fn ifStatement(&mut self) -> Result<Statement, ParseError> {
		if let Err(e) = self.consume(TokenType::ParenOpen, "Expected '(' after if.") {
			return Err(e);
		}
		let condition = match self.expression() {
			Ok(e) => e,
			Err(e) => return Err(e),
		};
		if let Err(e) = self.consume(TokenType::ParenClose, "Expected ')' after if condition.") {
			return Err(e);
		}
		
		let thenBranch = match self.statement() {
			Ok(v) => Box::new(v),
			Err(e) => return Err(e),
		};
		let mut elseBranch = None;
		if self.matchToken(&[TokenType::Else]) {
			elseBranch = match self.statement() {
				Ok(v) => Some(Box::new(v)),
				Err(e) => return Err(e),
			}
		}
		
		Ok(Statement::If { condition, thenBranch, elseBranch })
	}
	
	fn printStatement(&mut self) -> Result<Statement, ParseError> {
		let expr = match self.expression() {
			Ok(expr) => expr,
			Err(e) => return Err(e),
		};
		
		if let Err(e) = self.consume(TokenType::Semicolon, "Expected ';' after print.") {
			return Err(e);
		}
		Ok(Statement::Print(Box::new(expr)))
	}
	
	fn varDeclaration(&mut self) -> Result<Statement, ParseError> {
		let name = match self.consume(TokenType::Identifier, "Expected variable name.") {
			Ok(token) => token.clone(),
			Err(e) => return Err(e),
		};
		
		let mut initializer = Expression::Literal(Literal::Null);
		if self.matchToken(&[TokenType::Equal]) {
			initializer = match self.expression() {
				Ok(expr) => expr,
				Err(e) => return Err(e),
			};
		}
		
		if let Err(e) = self.consume(TokenType::Semicolon, "Expected ';' after variable declaration.") {
			return Err(e);
		}
		Ok(Statement::Var { name, value: Box::new(initializer) })
	}
	
	fn expressionStatement(&mut self) -> Result<Statement, ParseError>  {
		let expr = match self.expression() {
			Ok(expr) => expr,
			Err(e) => return Err(e),
		};
		
		if let Err(e) = self.consume(TokenType::Semicolon, "Expected ';' after expression.") {
			return Err(e);
		}
		Ok(Statement::Expression(Box::new(expr)))
	}
	
	fn block(&mut self) -> Result<Vec<Statement>, ParseError> {
		let mut statements = Vec::new();
		
		while !self.check(&TokenType::BraceClose) && !self.isAtEnd() {
			match self.declaration() {
				Ok(s) => statements.push(s),
				Err(e) => return Err(e),
			}
		}
		
		if let Err(e) = self.consume(TokenType::BraceClose, "Expected '}' after block.") {
			return Err(e);
		}
		Ok(statements)
	}
	
	fn assignment(&mut self) -> Result<Expression, ParseError> {
		let expr = match self.or() {
			Ok(expr) => expr,
			Err(e) => return Err(e),
		};
		
		if self.matchToken(&[TokenType::Equal]) {
			let equals = self.previous().clone();
			let value = match self.assignment() {
				Ok(value) => value,
				Err(e) => return Err(e),
			};
			
			return match expr {
				Expression::Variable(name) => Ok(Expression::Assign { name: name.clone(), value: Box::new(value.clone()) }),
				_ => Err(ParseError(equals.clone(), "Invalid assignment target.".to_string()))
			}
		}
		
		Ok(expr)
	}
	
	fn or(&mut self) -> Result<Expression, ParseError> {
		let mut expr = match self.and() {
			Ok(expr) => expr,
			Err(e) => return Err(e),
		};
		
		while self.matchToken(&[TokenType::Or]) {
			let operator = self.previous().clone();
			let right = self.and();
			match right {
				Ok(right) => expr = Expression::Logical { left: Box::new(expr), operator, right: Box::new(right) },
				Err(e) => return Err(e),
			}
		}
		
		Ok(expr)
	}
	
	fn and(&mut self) -> Result<Expression, ParseError> {
		let mut expr = match self.equality() {
			Ok(expr) => expr,
			Err(e) => return Err(e),
		};
		
		while self.matchToken(&[TokenType::And]) {
			let operator = self.previous().clone();
			let right = self.equality();
			match right {
				Ok(right) => expr = Expression::Logical { left: Box::new(expr), operator, right: Box::new(right) },
				Err(e) => return Err(e),
			}
		}
		
		Ok(expr)
	}
	
	fn equality(&mut self) -> Result<Expression, ParseError> {
		let mut expr = match self.comparison() {
			Ok(expr) => expr,
			Err(e) => return Err(e),
		};
		
		while self.matchToken(&[TokenType::NotEqual, TokenType::EqualEqual]) {
			let operator = self.previous().clone();
			let right = self.comparison();
			match right {
				Ok(right) => expr = Expression::Binary { left: Box::new(expr), operator, right: Box::new(right) },
				Err(e) => return Err(e),
			}
		}
		
		Ok(expr)
	}
	
	fn comparison(&mut self) -> Result<Expression, ParseError> {
		let mut expr = match self.term() {
			Ok(expr) => expr,
			Err(e) => return Err(e),
		};
		
		while self.matchToken(&[TokenType::Greater, TokenType::GreaterEqual, TokenType::Less, TokenType::LessEqual]) {
			let operator = self.previous().clone();
			let right = self.term();
			match right {
				Ok(right) => expr = Expression::Binary { left: Box::new(expr), operator, right: Box::new(right) },
				Err(e) => return Err(e),
			}
		}
		
		Ok(expr)
	}
	
	fn term(&mut self) -> Result<Expression, ParseError> {
		let mut expr = match self.factor() {
			Ok(expr) => expr,
			Err(e) => return Err(e),
		};
		
		while self.matchToken(&[TokenType::Minus, TokenType::Plus]) {
			let operator = self.previous().clone();
			let right = self.factor();
			match right {
				Ok(right) => expr = Expression::Binary { left: Box::new(expr), operator, right: Box::new(right) },
				Err(e) => return Err(e),
			}
		}
		
		Ok(expr)
	}
	
	fn factor(&mut self) -> Result<Expression, ParseError> {
		let mut expr = match self.unary() {
			Ok(expr) => expr,
			Err(e) => return Err(e),
		};
		
		while self.matchToken(&[TokenType::Slash, TokenType::Star]) {
			let operator = self.previous().clone();
			let right = self.unary();
			match right {
				Ok(right) => expr = Expression::Binary { left: Box::new(expr), operator, right: Box::new(right) },
				Err(e) => return Err(e),
			}
		}
		
		Ok(expr)
	}
	
	fn unary(&mut self) -> Result<Expression, ParseError> {
		while self.matchToken(&[TokenType::Not, TokenType::Minus]) {
			let operator = self.previous().clone();
			let right = self.unary();
			return match right {
				Ok(right) => Ok(Expression::Unary { operator, right: Box::new(right) }),
				Err(e) => Err(e),
			};
		}
		
		self.primary()
	}
	
	fn primary(&mut self) -> Result<Expression, ParseError> {
		if self.matchToken(&[TokenType::False]) { return Ok(Expression::Literal(Literal::Boolean(false))); }
		if self.matchToken(&[TokenType::True]) { return Ok(Expression::Literal(Literal::Boolean(true))); }
		if self.matchToken(&[TokenType::Null]) { return Ok(Expression::Literal(Literal::Null)); }
		
		if self.matchToken(&[TokenType::Number, TokenType::String]) {
			return Ok(Expression::Literal(self.previous().literal.clone()));
		}
		
		if self.matchToken(&[TokenType::Identifier]) {
			return Ok(Expression::Variable(self.previous().clone()));
		}
		
		if self.matchToken(&[TokenType::ParenOpen]) {
			let expr = match self.expression() {
				Ok(expr) => expr,
				Err(e) => return Err(e),
			};
			
			if let Err(e) = self.consume(TokenType::ParenClose, "Expected ')' after expression.") {
				return Err(e);
			}
			return Ok(Expression::Grouping(Box::new(expr)));
		}
		
		Err(ParseError(self.peek().clone(), "Expected expression.".to_string()))
	}
	
	fn consume(&mut self, tokenType: TokenType, message: &str) -> Result<&Token, ParseError> {
		if self.check(&tokenType) {
			return Ok(self.advance());
		}
		
		Err(ParseError(self.peek().clone(), message.to_string()))
	}
	
	fn matchToken(&mut self, types: &[TokenType]) -> bool {
		for tokenType in types {
			if self.check(tokenType) {
				self.advance();
				return true;
			}
		}
		
		false
	}
	
	fn check(&self, tokenType: &TokenType) -> bool {
		if self.isAtEnd() {
			return false;
		}
		self.peek().tokenType == *tokenType
	}
	
	fn advance(&mut self) -> &Token {
		if !self.isAtEnd() {
			self.current += 1;
		}
		self.previous()
	}
	
	fn isAtEnd(&self) -> bool {
		self.peek().tokenType == TokenType::EOF
	}
	
	fn peek(&self) -> &Token {
		&self.tokens[self.current]
	}
	
	fn previous(&self) -> &Token {
		&self.tokens[self.current - 1]
	}
	
	fn synchronize(&mut self) {
		self.advance();
		
		while !self.isAtEnd() {
			if self.previous().tokenType == TokenType::Semicolon {
				return;
			}
			
			match self.peek().tokenType {
				TokenType::If | TokenType::Else | TokenType::IfEnd |
				TokenType::Func | TokenType::FuncEnd |
				TokenType::For | TokenType::ForEnd |
				TokenType::While | TokenType::WhileEnd |
				TokenType::Print | TokenType::Return | TokenType::Var => return,
				_ => {},
			}
			
			self.advance();
		}
	}
}
