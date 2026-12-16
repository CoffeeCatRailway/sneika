use std::cmp::PartialEq;
use std::fmt::Display;
use std::ops::{Add, Div, Mul, Neg, Not, Sub};

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum TokenType {
	// 1 characters
	ParenOpen, ParenClose, BraceOpen, BraceClose, Semicolon,	// o e { } ;
	Dot, Plus, Minus, Slash, Star,								// . + - / *

	// 1-2 characters
	Not, NotEqual,												// ! !=
	Equal, EqualEqual,											// = ==
	Greater, GreaterEqual,										// > >=
	Less, LessEqual,											// < <=

	// literals
	Identifier, String, Number,									// VAR "string" 0.0
	True, False, Null,											// tru folse

	// keywords
	Or, And,													// atre ane
	If, Else, IfEnd, 											// ife else ifende
	Func, FuncEnd,												// fanke fankende
	For, ForEnd,												// fo foende
	While, WhileEnd,											// wale walende
	Print, Return, Var,											// printe ritune vare

	EOF,
}

#[derive(Debug, Clone)]
pub struct Token {
	pub tokenType: TokenType,
	pub lexeme: String,
	pub literal: Literal,
	pub line: usize,
}

impl Token {
	pub fn new(tokenType: TokenType, lexeme: String, literal: Literal, line: usize) -> Token {
		Token {
			tokenType,
			lexeme,
			literal,
			line,
		}
	}
}

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub enum Literal {
	String(String),
	Integer(i64),
	Float(f64),
	Boolean(bool),
	Null,
}

impl Display for Literal {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Literal::String(s) => write!(f, "{}", s),
			Literal::Integer(i) => write!(f, "{}", i),
			Literal::Float(fl) => write!(f, "{}", fl),
			Literal::Boolean(b) => write!(f, "{}", b),
			Literal::Null => write!(f, "nale"),
		}
	}
}

impl Add for Literal {
	type Output = Literal;
	fn add(self, other: Literal) -> Literal {
		match (self, other) {
			(Literal::String(l), Literal::String(r)) => Literal::String(format!("{}{}", l, r)),
			
			(Literal::String(l), Literal::Integer(r)) => Literal::String(format!("{}{}", l, r)),
			(Literal::Integer(l), Literal::String(r)) => Literal::String(format!("{}{}", l, r)),
			
			(Literal::String(l), Literal::Float(r)) => Literal::String(format!("{}{}", l, r)),
			(Literal::Float(l), Literal::String(r)) => Literal::String(format!("{}{}", l, r)),
			
			(Literal::String(l), Literal::Boolean(r)) => Literal::String(format!("{}{}", l, r)),
			(Literal::Boolean(l), Literal::String(r)) => Literal::String(format!("{}{}", l, r)),
			
			(Literal::Integer(l), Literal::Integer(r)) => Literal::Integer(l.overflowing_add(r).0),
			(Literal::Float(l), Literal::Float(r)) => Literal::Float(l + r),
			(Literal::Integer(l), Literal::Float(r)) => Literal::Float((l as f64) + r),
			(Literal::Float(l), Literal::Integer(r)) => Literal::Float(l + (r as f64)),
			
			(_, _) => Literal::Null,
		}
	}
}

impl Sub for Literal {
	type Output = Literal;
	
	fn sub(self, other: Self) -> Literal {
		match (self, other) {
			(Literal::Integer(l), Literal::Integer(r)) => Literal::Integer(l.overflowing_sub(r).0),
			(Literal::Float(l), Literal::Float(r)) => Literal::Float(l - r),
			(Literal::Integer(l), Literal::Float(r)) => Literal::Float((l as f64) - r),
			(Literal::Float(l), Literal::Integer(r)) => Literal::Float(l - (r as f64)),
			(_, _) => Literal::Null,
		}
	}
}

impl Div for Literal {
	type Output = Literal;
	fn div(self, other: Self) -> Literal {
		match (self, other) {
			(Literal::Integer(l), Literal::Integer(r)) => Literal::Integer(l.overflowing_div(r).0),
			(Literal::Float(l), Literal::Float(r)) => Literal::Float(l / r),
			(Literal::Integer(l), Literal::Float(r)) => Literal::Float((l as f64) / r),
			(Literal::Float(l), Literal::Integer(r)) => Literal::Float(l / (r as f64)),
			(_, _) => Literal::Null,
		}
	}
}

impl Mul for Literal {
	type Output = Literal;
	fn mul(self, other: Self) -> Literal {
		match (self, other) {
			(Literal::Integer(l), Literal::Integer(r)) => Literal::Integer(l.overflowing_mul(r).0),
			(Literal::Float(l), Literal::Float(r)) => Literal::Float(l * r),
			(Literal::Integer(l), Literal::Float(r)) => Literal::Float((l as f64) * r),
			(Literal::Float(l), Literal::Integer(r)) => Literal::Float(l * (r as f64)),
			(_, _) => Literal::Null,
		}
	}
}

impl Neg for Literal {
	type Output = Literal;
	fn neg(self) -> Literal {
		match self {
			Literal::Integer(i) => Literal::Integer(-i),
			Literal::Float(f) => Literal::Float(-f),
			_ => Literal::Null,
		}
	}
}

impl Not for Literal {
	type Output = Literal;
	
	fn not(self) -> Literal {
		match self {
			Literal::Boolean(b) => Literal::Boolean(!b),
			_ => Literal::Null,
		}
	}
}
