use crate::error::{SneikaResult, SneikaError};
use crate::literal::Literal;
use crate::token::{Expression, Id, Statement, Token, TokenType};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

static EXPRESSION_ID: AtomicU64 = AtomicU64::new(0);

fn nextId() -> Id {
	EXPRESSION_ID.fetch_add(1, Ordering::Relaxed)
}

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
	
	pub fn parse(&mut self) -> SneikaResult<Vec<Statement>> {
		let mut statements = Vec::new();
		while !self.isAtEnd() {
			if let Some(statement) = self.declaration()? {
				statements.push(statement);
			}
		}
		Ok(statements)
	}
	
	fn expression(&mut self) -> SneikaResult<Expression> {
		self.assignment()
	}
	
	fn declaration(&mut self) -> SneikaResult<Option<Statement>> {
		if self.matchToken(&[TokenType::Func]) {
			return match self.function() {
				Ok(statement) => Ok(Some(statement)),
				Err(_) => {
					self.synchronize();
					Ok(None)
				},
			}
		}
		if self.matchToken(&[TokenType::Var]) {
			return match self.varDeclaration() {
				Ok(statement) => Ok(Some(statement)),
				Err(_) => {
					self.synchronize();
					Ok(None)
				},
			}
		}
		
		match self.statement() {
			Ok(statement) => Ok(Some(statement)),
			Err(_) => {
				self.synchronize();
				Ok(None)
			}
		}
	}
	
	fn statement(&mut self) -> SneikaResult<Statement> {
		if self.matchToken(&[TokenType::For]) {
			return self.forStatement();
		}
		if self.matchToken(&[TokenType::If]) {
			return self.ifStatement();
		}
		if self.matchToken(&[TokenType::Print]) {
			return self.printStatement();
		}
		if self.matchToken(&[TokenType::Return]) {
			return self.returnStatement();
		}
		if self.matchToken(&[TokenType::While]) {
			return self.whileStatement();
		}
		if self.matchToken(&[TokenType::BraceOpen]) {
			return self.block();
		}
		
		self.expressionStatement()
	}
	
	fn forStatement(&mut self) -> SneikaResult<Statement> {
		self.consume(TokenType::ParenOpen, "Expected '(' after for.")?;
		
		let initializer = if self.matchToken(&[TokenType::Semicolon]) {
			None
		} else if self.matchToken(&[TokenType::Var]) {
			Some(self.varDeclaration()?)
		} else {
			Some(self.expressionStatement()?)
		};
		
		let mut condition = if !self.check(TokenType::Semicolon) {
			Some(self.expression()?)
		} else {
			None
		};
		self.consume(TokenType::Semicolon, "Expected ';' after for loop condition.")?;
		
		let increment = if !self.check(TokenType::ParenClose) {
			Some(self.expression()?)
		} else {
			None
		};
		self.consume(TokenType::ParenClose, "Expected ')' after for clauses.")?;
		
		let mut body = self.statement()?;
		
		if let Some(increment) = increment {
			body = Statement::Block(Rc::new(vec![body, Statement::Expression(Box::new(increment))]));
		}
		
		if let None = condition {
			condition = Some(Expression::Literal(Rc::new(Literal::Boolean(true))));
		}
		if let Some(condition) = condition {
			body = Statement::While { condition, body: Box::new(body) };
		}
		
		if let Some(initializer) = initializer {
			body = Statement::Block(Rc::new(vec![initializer, body]));
		}
		
		Ok(body)
	}
	
	fn ifStatement(&mut self) -> SneikaResult<Statement> {
		self.consume(TokenType::ParenOpen, "Expected '(' after if.")?;
		let condition = self.expression()?;
		self.consume(TokenType::ParenClose, "Expected ')' after if condition.")?;
		
		let thenBranch = Box::new(self.statement()?);
		let  elseBranch = if self.matchToken(&[TokenType::Else]) {
			Some(Box::new(self.statement()?))
		} else {
			None
		};
		
		Ok(Statement::If { condition, thenBranch, elseBranch })
	}
	
	fn printStatement(&mut self) -> SneikaResult<Statement> {
		let expr = self.expression()?;
		
		self.consume(TokenType::Semicolon, "Expected ';' after print.")?;
		Ok(Statement::Print(expr))
	}
	
	fn returnStatement(&mut self) -> SneikaResult<Statement> {
		let keyword = self.previous().clone();
		let value = if !self.check(TokenType::Semicolon) {
			Some(self.expression()?)
		} else {
			None
		};
		self.consume(TokenType::Semicolon, "Expected ';' after return value.")?;
		Ok(Statement::Return { keyword, value })
	}
	
	fn varDeclaration(&mut self) -> SneikaResult<Statement> {
		let name = self.consume(TokenType::Identifier, "Expected variable name.")?.clone();
		
		let initializer = if self.matchToken(&[TokenType::Equal]) {
			Some(self.expression()?)
		} else {
			None
		};
		
		self.consume(TokenType::Semicolon, "Expected ';' after variable declaration.")?;
		Ok(Statement::Var { name, value: initializer })
	}
	
	fn whileStatement(&mut self) -> SneikaResult<Statement> {
		self.consume(TokenType::ParenOpen, "Expected '(' after while.")?;
		let condition = self.expression()?;
		self.consume(TokenType::ParenClose, "Expected ')' after while condition.")?;
		
		let body = Box::new(self.statement()?);
		Ok(Statement::While { condition, body })
	}
	
	fn expressionStatement(&mut self) -> SneikaResult<Statement>  {
		let expr = self.expression()?;
		self.consume(TokenType::Semicolon, "Expected ';' after expression.")?;
		Ok(Statement::Expression(Box::new(expr)))
	}
	
	fn function(&mut self) -> SneikaResult<Statement> {
		let name = self.consume(TokenType::Identifier, "Expected function name.")?.clone();
		
		self.consume(TokenType::ParenOpen, "Expected '(' after function.")?;
		let mut parameters = Vec::new();
		if !self.check(TokenType::ParenClose) {
			loop {
				if parameters.len() >= 255 {
					return Err(SneikaError::Parser(self.peek().line, "Max function parameters is 255.".to_string()));
				}
				parameters.push(self.consume(TokenType::Identifier, "Expected parameter name.")?.lexeme.clone());
				
				if !self.matchToken(&[TokenType::Comma]) {
					break;
				}
			}
		}
		self.consume(TokenType::ParenClose, "Expected ')' after parameters.")?;
		
		self.consume(TokenType::BraceOpen, "Expected '{' before function body.")?;
		let body = if let Statement::Block(statements) = self.block()? {
			statements
		} else {
			return Err(SneikaError::Parser(self.peek().line, "Expected function body.".to_string()));
		};
		Ok(Statement::Function { name: name.clone(), parameters: Rc::new(parameters), body })
	}
	
	fn block(&mut self) -> SneikaResult<Statement> {
		let mut statements = Vec::new();
		
		while !self.check(TokenType::BraceClose) && !self.isAtEnd() {
			if let Some(statement) = self.declaration()? {
				statements.push(statement);
			}
		}
		
		self.consume(TokenType::BraceClose, "Expected '}' after block.")?;
		Ok(Statement::Block(Rc::new(statements)))
	}
	
	fn assignment(&mut self) -> SneikaResult<Expression> {
		let expr = self.or()?;
		
		if self.matchToken(&[TokenType::Equal]) {
			let equals = self.previous().clone();
			let value = self.assignment()?;
			
			return if let Expression::Variable { name, .. } = expr {
				Ok(Expression::Assign { id: nextId(), name, value: Box::new(value) })
			} else {
				Err(SneikaError::Parser(equals.line, format!("Invalid assignment target '{}'.", equals.lexeme)))
			}
		}
		
		Ok(expr)
	}
	
	fn or(&mut self) -> SneikaResult<Expression> {
		let mut expr = self.and()?;
		
		while self.matchToken(&[TokenType::Or]) {
			let operator = self.previous().clone();
			let right = self.and()?;
			expr = Expression::Logical { left: Box::new(expr), operator, right: Box::new(right) };
		}
		
		Ok(expr)
	}
	
	fn and(&mut self) -> SneikaResult<Expression> {
		let mut expr = self.equality()?;
		
		while self.matchToken(&[TokenType::And]) {
			let operator = self.previous().clone();
			let right = self.equality()?;
			expr = Expression::Logical { left: Box::new(expr), operator, right: Box::new(right) };
		}
		
		Ok(expr)
	}
	
	fn equality(&mut self) -> SneikaResult<Expression> {
		let mut expr = self.comparison()?;
		
		while self.matchToken(&[TokenType::NotEqual, TokenType::EqualEqual]) {
			let operator = self.previous().clone();
			let right = self.comparison()?;
			expr = Expression::Binary { left: Box::new(expr), operator, right: Box::new(right) };
		}
		
		Ok(expr)
	}
	
	fn comparison(&mut self) -> SneikaResult<Expression> {
		let mut expr = self.term()?;
		
		while self.matchToken(&[TokenType::Greater, TokenType::GreaterEqual, TokenType::Less, TokenType::LessEqual]) {
			let operator = self.previous().clone();
			let right = self.term()?;
			expr = Expression::Binary { left: Box::new(expr), operator, right: Box::new(right) };
		}
		
		Ok(expr)
	}
	
	fn term(&mut self) -> SneikaResult<Expression> {
		let mut expr = self.factor()?;
		
		while self.matchToken(&[TokenType::Minus, TokenType::Plus]) {
			let operator = self.previous().clone();
			let right = self.factor()?;
			expr = Expression::Binary { left: Box::new(expr), operator, right: Box::new(right) };
		}
		
		Ok(expr)
	}
	
	fn factor(&mut self) -> SneikaResult<Expression> {
		let mut expr = self.unary()?;
		
		while self.matchToken(&[TokenType::Slash, TokenType::Star]) {
			let operator = self.previous().clone();
			let right = self.unary()?;
			expr = Expression::Binary { left: Box::new(expr), operator, right: Box::new(right) };
		}
		
		Ok(expr)
	}
	
	fn unary(&mut self) -> SneikaResult<Expression> {
		while self.matchToken(&[TokenType::Not, TokenType::Minus]) {
			let operator = self.previous().clone();
			let right = self.unary()?;
			return Ok(Expression::Unary { operator, right: Box::new(right) });
		}
		
		self.call()
	}
	
	fn call(&mut self) -> SneikaResult<Expression> {
		let mut expr = self.primary()?;
		
		loop {
			if self.matchToken(&[TokenType::ParenOpen]) {
				expr = self.finishCall(expr)?;
			} else {
				break;
			}
		}
		
		Ok(expr)
	}
	
	fn finishCall(&mut self, callee: Expression) -> SneikaResult<Expression> {
		let mut arguments = Vec::new();
		if !self.check(TokenType::ParenClose) {
			loop {
				arguments.push(self.expression()?);
				if !self.matchToken(&[TokenType::Comma]) {
					break;
				}
			}
		}
		let paren = self.consume(TokenType::ParenClose, "Expected ')' after arguments.")?;
		Ok(Expression::Call { callee: Box::new(callee), paren: paren.clone(), arguments: Rc::new(arguments) })
	}
	
	fn primary(&mut self) -> SneikaResult<Expression> {
		if self.matchToken(&[TokenType::False]) { return Ok(Expression::Literal(Rc::new(Literal::Boolean(false)))); }
		if self.matchToken(&[TokenType::True]) { return Ok(Expression::Literal(Rc::new(Literal::Boolean(true)))); }
		if self.matchToken(&[TokenType::Null]) { return Ok(Expression::Literal(Rc::new(Literal::Null))); }
		
		if self.matchToken(&[TokenType::Number, TokenType::String]) {
			return Ok(Expression::Literal(self.previous().literal.clone()));
		}
		
		if self.matchToken(&[TokenType::Identifier]) {
			return Ok(Expression::Variable { id: nextId(), name: self.previous().clone() });
		}
		
		if self.matchToken(&[TokenType::ParenOpen]) {
			let expr = self.expression()?;
			
			self.consume(TokenType::ParenClose, "Expected ')' after expression.")?;
			return Ok(Expression::Grouping(Box::new(expr)));
		}
		
		Err(SneikaError::Parser(self.peek().line, "Expected expression.".to_string()))
	}
	
	fn consume(&mut self, tokenType: TokenType, message: &str) -> SneikaResult<&Token> {
		if self.check(tokenType) {
			return Ok(self.advance());
		}
		
		Err(SneikaError::Parser(self.peek().line, message.to_string()))
	}
	
	fn matchToken(&mut self, types: &[TokenType]) -> bool {
		for tokenType in types {
			if self.check(*tokenType) {
				self.advance();
				return true;
			}
		}
		false
	}
	
	fn check(&self, tokenType: TokenType) -> bool {
		if self.isAtEnd() {
			return false;
		}
		self.peek().tokenType == tokenType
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
