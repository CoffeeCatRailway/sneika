use crate::container::AnyContainer;
use crate::errorToken;
use crate::expression::Expression;
use crate::token::{Token, TokenType};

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
	
	pub fn parse(&mut self) -> Expression {
		self.expression()
	}
	
	fn expression(&mut self) -> Expression {
		self.equality()
	}
	
	fn equality(&mut self) -> Expression {
		let mut expr = self.comparison();
		
		while self.exprMatch(&[TokenType::NotEqual, TokenType::EqualEqual]) {
			let operator = self.previous().clone();
			let right = self.comparison();
			expr = Expression::Binary { left: Box::new(expr), operator, right: Box::new(right) };
		}
		
		expr
	}
	
	fn comparison(&mut self) -> Expression {
		let mut expr = self.term();
		
		while self.exprMatch(&[TokenType::Greater, TokenType::GreaterEqual, TokenType::Less, TokenType::LessEqual]) {
			let operator = self.previous().clone();
			let right = self.term();
			expr = Expression::Binary { left: Box::new(expr), operator, right: Box::new(right) };
		}
		
		expr
	}
	
	fn term(&mut self) -> Expression {
		let mut expr = self.factor();
		
		while self.exprMatch(&[TokenType::Minus, TokenType::Plus]) {
			let operator = self.previous().clone();
			let right = self.factor();
			expr = Expression::Binary { left: Box::new(expr), operator, right: Box::new(right) };
		}
		
		expr
	}
	
	fn factor(&mut self) -> Expression {
		let mut expr = self.unary();
		
		while self.exprMatch(&[TokenType::Slash, TokenType::Star]) {
			let operator = self.previous().clone();
			let right = self.unary();
			expr = Expression::Binary { left: Box::new(expr), operator, right: Box::new(right) };
		}
		
		expr
	}
	
	fn unary(&mut self) -> Expression {
		while self.exprMatch(&[TokenType::Not, TokenType::Minus]) {
			let operator = self.previous().clone();
			let right = self.unary();
			return Expression::Unary { operator, right: Box::new(right) };
		}
		
		self.primary()
	}
	
	fn primary(&mut self) -> Expression {
		if self.exprMatch(&[TokenType::False]) { return Expression::Literal { value: AnyContainer::new(false) }; }
		if self.exprMatch(&[TokenType::True]) { return Expression::Literal { value: AnyContainer::new(true) }; }
		if self.exprMatch(&[TokenType::Null]) { return Expression::Literal { value: AnyContainer::empty() }; }
		
		if self.exprMatch(&[TokenType::Number, TokenType::String]) {
			return Expression::Literal { value: self.previous().literal.clone() }
		}
		
		if self.exprMatch(&[TokenType::ParenOpen]) {
			let expression = self.expression();
			self.consume(TokenType::ParenClose, "Expected ')' after expression.");
			return Expression::Grouping { expression: Box::new(expression) }
		}
		
		errorToken(self.peek(), "Expected expression.");
		panic!()
	}
	
	fn consume(&mut self, tokenType: TokenType, message: &str) -> &Token {
		if self.check(&tokenType) {
			return self.advance();
		}
		
		errorToken(self.peek(), message);
		panic!()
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
