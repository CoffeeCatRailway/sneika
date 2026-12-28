use crate::error::{SneikaResult, SneikaError};
use crate::literal::Literal;
use crate::token::{Token, TokenType};
use std::rc::Rc;

pub struct Scanner {
	source: String,
	tokens: Vec<Token>,
	
	start: usize,
	current: usize,
	line: usize,
}

impl Scanner {
	pub fn new(source: String) -> Scanner {
		Scanner {
			source,
			tokens: Vec::new(),
			
			start: 0,
			current: 0,
			line: 1,
		}
	}
	
	pub fn scanTokens(&mut self) -> SneikaResult<&Vec<Token>> {
		while !self.isAtEnd() {
			self.start = self.current;
			self.scanToken()?;
		}
		
		self.tokens.push(Token::new(TokenType::EOF, "".to_string(), self.line));
		Ok(&self.tokens)
	}
	
	fn isAtEnd(&self) -> bool {
		self.current >= self.source.len()
	}
	
	fn advance(&mut self) -> char {
		let ch = self.source.chars().nth(self.current).unwrap();
		self.current += 1;
		ch
	}
	
	fn addToken(&mut self, token: TokenType) {
		let text = self.source[self.start..self.current].to_string();
		self.tokens.push(Token::new(token, text, self.line));
	}
	
	fn scanToken(&mut self) -> SneikaResult<()> {
		let c = self.advance();
		match c {
			'(' => self.addToken(TokenType::ParenOpen),
			')' => self.addToken(TokenType::ParenClose),
			'{' => self.addToken(TokenType::BraceOpen),
			'}' => self.addToken(TokenType::BraceClose),
			';' => self.addToken(TokenType::Semicolon),
			',' => self.addToken(TokenType::Comma),
			'.' => self.addToken(TokenType::Dot),
			'+' => self.addToken(TokenType::Plus),
			'-' => self.addToken(TokenType::Minus),
			'*' => self.addToken(TokenType::Star),
			'!' => if self.matchChar('=') { self.addToken(TokenType::NotEqual); } else { self.addToken(TokenType::Not); },
			'=' => if self.matchChar('=') { self.addToken(TokenType::EqualEqual); } else { self.addToken(TokenType::Equal); },
			'<' => if self.matchChar('=') { self.addToken(TokenType::LessEqual); } else { self.addToken(TokenType::Less); },
			'>' => if self.matchChar('=') { self.addToken(TokenType::GreaterEqual); } else { self.addToken(TokenType::Greater); },
			'/' => if self.matchChar('/') {
				while self.peek() != '\n' && !self.isAtEnd() { self.advance(); }
			} else {
				self.addToken(TokenType::Slash)
			},
			
			' ' | '\r' | '\t' => {},
			'\n' => self.line += 1,
			
			'"' => self.string()?,
			
			'|' => if self.matchChar('|') { self.addToken(TokenType::Or) },
			'&' => if self.matchChar('&') { self.addToken(TokenType::And) },
			
			_ => if self.isDigit(c) {
				self.number();
			} else if self.isAlpha(c) {
				self.identifier();
			} else {
				return Err(SneikaError::Scanner(Some(self.line), format!("Unexpected character '{}'.", c)))
			},
		}
		Ok(())
	}
	
	fn string(&mut self) -> SneikaResult<()> {
		while self.peek() != '"' && !self.isAtEnd() {
			if self.peek() == '\n' {
				self.line += 1;
			}
			self.advance();
		}
		
		if self.isAtEnd() {
			return Err(SneikaError::Scanner(Some(self.line), "Unterminated string.".to_string()));
		}
		
		self.advance();
		
		let text = self.source[(self.start + 1)..(self.current - 1)].to_string();
		self.addToken(TokenType::String(Rc::new(Literal::String(Rc::new(text)))));
		Ok(())
	}
	
	fn number(&mut self) {
		while self.isDigit(self.peek()) {
			self.advance();
		}
		
		if self.peek() == '.' && self.isDigit(self.peekNext()) {
			self.advance();
			while self.isDigit(self.peek()) {
				self.advance();
			}
			self.addToken(TokenType::Number(Rc::new(Literal::Float(self.source[self.start..self.current].parse::<f64>().unwrap_or(0f64)))));
		} else {
			self.addToken(TokenType::Number(Rc::new(Literal::Integer(self.source[self.start..self.current].parse::<i64>().unwrap_or(0i64)))));
		}
	}
	
	fn identifier(&mut self) {
		while self.isAlphaNumeric(self.peek()) {
			self.advance();
		}
		
		let text = self.source[self.start..self.current].to_string();
		let lookup = match text.as_str() {
			"tru" => TokenType::True,
			"folse" => TokenType::False,
			"nale" => TokenType::Null,
			
			"atre" => TokenType::Or,
			"ane" => TokenType::And,
			
			"ife" => TokenType::If,
			"else" => TokenType::Else,
			"ifende" => TokenType::IfEnd,
			
			"fanke" => TokenType::Func,
			"fankende" => TokenType::FuncEnd,
			
			"fo" => TokenType::For,
			"foende" => TokenType::ForEnd,
			
			"wale" => TokenType::While,
			"walende" => TokenType::WhileEnd,
			
			"printe" => TokenType::Print,
			"ritune" => TokenType::Return,
			"vare" => TokenType::Var,
			_ => TokenType::Identifier,
		};
		self.addToken(lookup);
	}
	
	fn matchChar(&mut self, c: char) -> bool {
		if self.isAtEnd() { return false; }
		if self.source.chars().nth(self.current).unwrap() != c { return false; }
		self.current += 1;
		true
	}
	
	fn peek(&self) -> char {
		if self.isAtEnd() { return '\0'; }
		self.source.chars().nth(self.current).unwrap()
	}
	
	fn peekNext(&self) -> char {
		if self.current + 1 >= self.source.len() { return '\0'; }
		self.source.chars().nth(self.current + 1).unwrap()
	}
	
	fn isDigit(&self, c: char) -> bool {
		c >= '0' && c <= '9'
	}
	
	fn isAlpha(&self, c: char) -> bool {
		(c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || c == '_'
	}
	
	fn isAlphaNumeric(&self, c: char) -> bool {
		self.isDigit(c) || self.isAlpha(c)
	}
}
