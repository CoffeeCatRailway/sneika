use crate::error::{SneikaResult, SneikaError};
use crate::literal::Literal;
use crate::token::{Token, TokenType};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;

static KEYWORDS: LazyLock<HashMap<&'static str, TokenType>> = LazyLock::new(|| HashMap::from([
	("tru", TokenType::True),
	("folse", TokenType::False),
	("nale", TokenType::Null),
	
	("atre", TokenType::Or),
	("ane", TokenType::And),
	
	("ife", TokenType::If),
	("else", TokenType::Else),
	("ifende", TokenType::IfEnd),

	("fanke", TokenType::Func),
	("fankende", TokenType::FuncEnd),

	("fo", TokenType::For),
	("foende", TokenType::ForEnd),

	("wale", TokenType::While),
	("walende", TokenType::WhileEnd),

	("printe", TokenType::Print),
	("ritune", TokenType::Return),
	("vare", TokenType::Var),
]));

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
		
		self.tokens.push(Token::new(TokenType::EOF, "".to_string(), Rc::new(Literal::Null), self.line));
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
	
	fn addTokenNoLiteral(&mut self, token: TokenType) {
		self.addToken(token, Literal::Null);
	}
	
	fn addToken(&mut self, token: TokenType, literal: Literal) {
		let text = self.source[self.start..self.current].to_string();
		self.tokens.push(Token::new(token, text, Rc::new(literal), self.line));
	}
	
	fn scanToken(&mut self) -> SneikaResult<()> {
		let c = self.advance();
		match c {
			'(' => self.addTokenNoLiteral(TokenType::ParenOpen),
			')' => self.addTokenNoLiteral(TokenType::ParenClose),
			'{' => self.addTokenNoLiteral(TokenType::BraceOpen),
			'}' => self.addTokenNoLiteral(TokenType::BraceClose),
			';' => self.addTokenNoLiteral(TokenType::Semicolon),
			',' => self.addTokenNoLiteral(TokenType::Comma),
			'.' => self.addTokenNoLiteral(TokenType::Dot),
			'+' => self.addTokenNoLiteral(TokenType::Plus),
			'-' => self.addTokenNoLiteral(TokenType::Minus),
			'*' => self.addTokenNoLiteral(TokenType::Star),
			'!' => if self.matchChar('=') { self.addTokenNoLiteral(TokenType::NotEqual); } else { self.addTokenNoLiteral(TokenType::Not); },
			'=' => if self.matchChar('=') { self.addTokenNoLiteral(TokenType::EqualEqual); } else { self.addTokenNoLiteral(TokenType::Equal); },
			'<' => if self.matchChar('=') { self.addTokenNoLiteral(TokenType::LessEqual); } else { self.addTokenNoLiteral(TokenType::Less); },
			'>' => if self.matchChar('=') { self.addTokenNoLiteral(TokenType::GreaterEqual); } else { self.addTokenNoLiteral(TokenType::Greater); },
			'/' => if self.matchChar('/') {
				while self.peek() != '\n' && !self.isAtEnd() { self.advance(); }
			} else {
				self.addTokenNoLiteral(TokenType::Slash)
			},
			
			' ' | '\r' | '\t' => {},
			'\n' => self.line += 1,
			
			'"' => self.string()?,
			
			'|' => if self.matchChar('|') { self.addTokenNoLiteral(TokenType::Or) },
			'&' => if self.matchChar('&') { self.addTokenNoLiteral(TokenType::And) },
			
			_ => if self.isDigit(c) {
				self.number();
			} else if self.isAlpha(c) {
				self.identifier();
			} else {
				return Err(SneikaError::Scanner(self.line, format!("Unexpected character '{}'.", c)))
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
			return Err(SneikaError::Scanner(self.line, "Unterminated string.".to_string()));
		}
		
		self.advance();
		
		let text = self.source[(self.start + 1)..(self.current - 1)].to_string();
		self.addToken(TokenType::String, Literal::String(text));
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
			self.addToken(TokenType::Number, Literal::Float(self.source[self.start..self.current].parse::<f64>().unwrap_or(0f64)));
		} else {
			self.addToken(TokenType::Number, Literal::Integer(self.source[self.start..self.current].parse::<i64>().unwrap_or(0)));
		}
	}
	
	fn identifier(&mut self) {
		while self.isAlphaNumeric(self.peek()) {
			self.advance();
		}
		
		let text = self.source[self.start..self.current].to_string();
		let lookup = KEYWORDS.get(text.as_str());
		self.addTokenNoLiteral(*lookup.unwrap_or(&TokenType::Identifier));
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
