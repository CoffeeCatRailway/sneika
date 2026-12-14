use crate::container::AnyContainer;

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
	pub(crate) tokenType: TokenType,
	pub(crate) lexeme: String,
	pub(crate) literal: AnyContainer,
	pub(crate) line: usize,
}

impl Token {
	pub fn new(tokenType: TokenType, lexeme: String, literal: AnyContainer, line: usize) -> Token {
		Token {
			tokenType,
			lexeme,
			literal,
			line,
		}
	}
}
