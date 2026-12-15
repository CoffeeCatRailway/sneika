use crate::errorToken;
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
			match self.statement() {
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
		self.equality()
	}
	
	fn statement(&mut self) -> Result<Statement, ParseError> {
		if self.exprMatch(&[TokenType::Print]) {
			return self.printStatement();
		}
		
		self.expressionStatement()
	}
	
	fn printStatement(&mut self) -> Result<Statement, ParseError> {
		let expr = match self.expression() {
			Ok(expr) => expr,
			Err(msg) => return Err(msg),
		};
		
		let consume = self.consume(TokenType::Semicolon, "Expected ';' after print.");
		if consume.is_err() {
			return Err(consume.unwrap_err());
		}
		
		Ok(Statement::Print(Box::new(expr)))
	}
	
	fn expressionStatement(&mut self) -> Result<Statement, ParseError>  {
		let expr = match self.expression() {
			Ok(expr) => expr,
			Err(msg) => return Err(msg),
		};
		
		let consume = self.consume(TokenType::Semicolon, "Expected ';' after expression.");
		if consume.is_err() {
			return Err(consume.unwrap_err());
		}
		
		Ok(Statement::Expression(Box::new(expr)))
	}
	
	fn equality(&mut self) -> Result<Expression, ParseError> {
		let mut expr = match self.comparison() {
			Ok(expr) => expr,
			Err(msg) => return Err(msg),
		};
		
		while self.exprMatch(&[TokenType::NotEqual, TokenType::EqualEqual]) {
			let operator = self.previous().clone();
			let right = self.comparison();
			match right {
				Ok(right) => expr = Expression::Binary { left: Box::new(expr), operator, right: Box::new(right) },
				Err(msg) => return Err(msg),
			}
		}
		
		Ok(expr)
	}
	
	fn comparison(&mut self) -> Result<Expression, ParseError> {
		let mut expr = match self.term() {
			Ok(expr) => expr,
			Err(msg) => return Err(msg),
		};
		
		while self.exprMatch(&[TokenType::Greater, TokenType::GreaterEqual, TokenType::Less, TokenType::LessEqual]) {
			let operator = self.previous().clone();
			let right = self.term();
			match right {
				Ok(right) => expr = Expression::Binary { left: Box::new(expr), operator, right: Box::new(right) },
				Err(msg) => return Err(msg),
			}
		}
		
		Ok(expr)
	}
	
	fn term(&mut self) -> Result<Expression, ParseError> {
		let mut expr = match self.factor() {
			Ok(expr) => expr,
			Err(msg) => return Err(msg),
		};
		
		while self.exprMatch(&[TokenType::Minus, TokenType::Plus]) {
			let operator = self.previous().clone();
			let right = self.factor();
			match right {
				Ok(right) => expr = Expression::Binary { left: Box::new(expr), operator, right: Box::new(right) },
				Err(msg) => return Err(msg),
			}
		}
		
		Ok(expr)
	}
	
	fn factor(&mut self) -> Result<Expression, ParseError> {
		let mut expr = match self.unary() {
			Ok(expr) => expr,
			Err(msg) => return Err(msg),
		};
		
		while self.exprMatch(&[TokenType::Slash, TokenType::Star]) {
			let operator = self.previous().clone();
			let right = self.unary();
			match right {
				Ok(right) => expr = Expression::Binary { left: Box::new(expr), operator, right: Box::new(right) },
				Err(msg) => return Err(msg),
			}
		}
		
		Ok(expr)
	}
	
	fn unary(&mut self) -> Result<Expression, ParseError> {
		while self.exprMatch(&[TokenType::Not, TokenType::Minus]) {
			let operator = self.previous().clone();
			let right = self.unary();
			return match right {
				Ok(right) => Ok(Expression::Unary { operator, right: Box::new(right) }),
				Err(msg) => Err(msg),
			}
		}
		
		self.primary()
	}
	
	fn primary(&mut self) -> Result<Expression, ParseError> {
		if self.exprMatch(&[TokenType::False]) { return Ok(Expression::Literal(Literal::Boolean(false))); }
		if self.exprMatch(&[TokenType::True]) { return Ok(Expression::Literal(Literal::Boolean(true))); }
		if self.exprMatch(&[TokenType::Null]) { return Ok(Expression::Literal(Literal::Null)); }
		
		if self.exprMatch(&[TokenType::Number, TokenType::String]) {
			return Ok(Expression::Literal(self.previous().literal.clone()))
		}
		
		if self.exprMatch(&[TokenType::ParenOpen]) {
			let expr = match self.expression() {
				Ok(expr) => expr,
				Err(msg) => return Err(msg),
			};
			
			let consume = self.consume(TokenType::ParenClose, "Expected ')' after expression.");
			if consume.is_err() {
				return Err(consume.unwrap_err());
			}
			
			return Ok(Expression::Grouping(Box::new(expr)))
		}
		
		Err(ParseError(self.peek().clone(), "Expected expression.".to_string()))
	}
	
	fn consume(&mut self, tokenType: TokenType, message: &str) -> Result<&Token, ParseError> {
		if self.check(&tokenType) {
			return Ok(self.advance());
		}
		
		Err(ParseError(self.peek().clone(), message.to_string()))
	}
	
	fn exprMatch(&mut self, types: &[TokenType]) -> bool {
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
