use crate::error_handler;
use crate::expression::Expression;
use crate::literal::Literal;
use crate::statement::Statement;
use crate::token::{Token, TokenType};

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
				Ok(statement) => if let Some(statement) = statement {
					statements.push(statement);
				},
				Err(e) => {
					error_handler::errorToken(&e.0, e.1.as_str());
					break;
				},
			}
		}
		statements
	}
	
	fn expression(&mut self) -> Result<Expression, ParseError> {
		self.assignment()
	}
	
	fn declaration(&mut self) -> Result<Option<Statement>, ParseError> {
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
	
	fn statement(&mut self) -> Result<Statement, ParseError> {
		if self.matchToken(&[TokenType::For]) {
			return self.forStatement();
		}
		if self.matchToken(&[TokenType::If]) {
			return self.ifStatement();
		}
		if self.matchToken(&[TokenType::Print]) {
			return self.printStatement();
		}
		if self.matchToken(&[TokenType::While]) {
			return self.whileStatement();
		}
		if self.matchToken(&[TokenType::BraceOpen]) {
			return match self.block() {
				Ok(v) => Ok(Statement::Block(v)),
				Err(e) => Err(e),
			};
		}
		
		self.expressionStatement()
	}
	
	fn forStatement(&mut self) -> Result<Statement, ParseError> {
		if let Err(e) = self.consume(TokenType::ParenOpen, "Expected '(' after for.") {
			return Err(e);
		}
		
		let initializer = if self.matchToken(&[TokenType::Semicolon]) {
			None
		} else if self.matchToken(&[TokenType::Var]) {
			Some(match self.varDeclaration() {
				Ok(v) => v,
				Err(e) => return Err(e),
			})
		} else {
			Some(match self.expressionStatement() {
				Ok(v) => v,
				Err(e) => return Err(e),
			})
		};
		
		let mut condition = if !self.check(TokenType::Semicolon) {
			match self.expression() {
				Ok(v) => Some(v),
				Err(e) => return Err(e),
			}
		} else {
			None
		};
		if let Err(e) = self.consume(TokenType::Semicolon, "Expected ';' after for loop condition.") {
			return Err(e);
		}
		
		let increment = if !self.check(TokenType::ParenClose) {
			match self.expression() {
				Ok(v) => Some(v),
				Err(e) => return Err(e),
			}
		} else {
			None
		};
		if let Err(e) = self.consume(TokenType::ParenClose, "Expected ')' after for clauses.") {
			return Err(e);
		}
		
		let mut body = match self.statement() {
			Ok(v) => v,
			Err(e) => return Err(e),
		};
		
		if let Some(increment) = increment {
			body = Statement::Block(vec![body, Statement::Expression(Box::new(increment))]);
		}
		
		if let None = condition {
			condition = Some(Expression::Literal(Literal::Boolean(true)));
		}
		if let Some(condition) = condition {
			body = Statement::While { condition, body: Box::new(body) };
		}
		
		if let Some(initializer) = initializer {
			body = Statement::Block(vec![initializer, body]);
		}
		
		Ok(body)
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
		Ok(Statement::Print(expr))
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
		Ok(Statement::Var { name, value: initializer })
	}
	
	fn whileStatement(&mut self) -> Result<Statement, ParseError> {
		if let Err(e) = self.consume(TokenType::ParenOpen, "Expected '(' after while.") {
			return Err(e);
		}
		let condition = match self.expression() {
			Ok(e) => e,
			Err(e) => return Err(e),
		};
		if let Err(e) = self.consume(TokenType::ParenClose, "Expected ')' after while condition.") {
			return Err(e);
		}
		let body = match self.statement() {
			Ok(v) => Box::new(v),
			Err(e) => return Err(e),
		};
		Ok(Statement::While { condition, body })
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
	
	fn function(&mut self) -> Result<Statement, ParseError> {
		let name = self.consume(TokenType::Identifier, "Expected function name.")?.clone();
		self.consume(TokenType::ParenOpen, "Expected '(' after function.")?;
		let mut parameters = Vec::new();
		if !self.check(TokenType::ParenClose) {
			loop {
				if parameters.len() >= 255 {
					return Err(ParseError(self.peek().clone(), "Can't have more than 255 parameters.".to_string()))
				}
				parameters.push(self.consume(TokenType::Identifier, "Expected parameter name.")?.clone());
				
				if !self.matchToken(&[TokenType::Dot]) {
					break;
				}
			}
		}
		self.consume(TokenType::ParenClose, "Expected ')' after parameters.")?;
		
		self.consume(TokenType::BraceOpen, "Expected '{' before function body.")?;
		let body = self.block()?;
		Ok(Statement::Function { name: name.clone(), parameters, body })
	}
	
	fn block(&mut self) -> Result<Vec<Statement>, ParseError> {
		let mut statements = Vec::new();
		
		while !self.check(TokenType::BraceClose) && !self.isAtEnd() {
			match self.declaration() {
				Ok(statement) => if let Some(statement) = statement {
					statements.push(statement);
				},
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
			let right = self.unary()?;
			return Ok(Expression::Unary { operator, right: Box::new(right) });
		}
		
		self.call()
	}
	
	fn call(&mut self) -> Result<Expression, ParseError> {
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
	
	fn finishCall(&mut self, callee: Expression) -> Result<Expression, ParseError> {
		let mut arguments = Vec::new();
		if !self.check(TokenType::ParenClose) {
			loop {
				if arguments.len() >= 255 {
					return Err(ParseError(self.peek().clone(), "Can't have more than 255 arguments.".to_string()))
				}
				arguments.push(self.expression()?);
				
				if !self.matchToken(&[TokenType::Dot]) {
					break;
				}
			}
		}
		let paren = self.consume(TokenType::ParenClose, "Expected ')' after arguments.")?;
		Ok(Expression::Call { callee: Box::new(callee), paren: paren.clone(), arguments })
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
		if self.check(tokenType) {
			return Ok(self.advance());
		}
		
		Err(ParseError(self.peek().clone(), message.to_string()))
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
