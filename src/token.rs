use crate::literal::Literal;
use std::cmp::PartialEq;
use std::rc::Rc;

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum TokenType {
	// 1 characters
	ParenOpen, ParenClose, BraceOpen, BraceClose, Semicolon,	// ( ) { } ;
	Comma, Dot, Plus, Minus, Slash, Star,						// , . + - / *

	// 1-2 characters
	Not, NotEqual,												// ! !=
	Equal, EqualEqual,											// = ==
	Greater, GreaterEqual,										// > >=
	Less, LessEqual,											// < <=

	// literals
	Identifier, String, Number,									// VAR "string" 0/0.0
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

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
	pub tokenType: TokenType,
	pub lexeme: String,
	pub literal: Rc<Literal>,
	pub line: usize,
}

impl Token {
	pub fn new(tokenType: TokenType, lexeme: String, literal: Rc<Literal>, line: usize) -> Token {
		Token {
			tokenType,
			lexeme,
			literal,
			line,
		}
	}
}

pub type Id = u64;

#[derive(Debug, Clone)]
pub enum Expression {
	Assign { id: Id, name: Token, value: Box<Expression> },
	Binary { left: Box<Expression>, operator: Token, right: Box<Expression> },
	Call { callee: Box<Expression>, paren: Token, arguments: Rc<Vec<Expression>> },
	Grouping(Box<Expression>),
	Literal(Rc<Literal>),
	Logical { left: Box<Expression>, operator: Token, right: Box<Expression> },
	Unary { operator: Token, right: Box<Expression> },
	Variable { id: Id, name: Token },
}

#[derive(Debug, Clone)]
pub enum Statement {
	Block(Rc<Vec<Statement>>),
	Expression(Box<Expression>),
	Function { name: Token, parameters: Rc<Vec<String>>, body: Rc<Vec<Statement>> },
	If { condition: Expression, thenBranch: Box<Statement>, elseBranch: Option<Box<Statement>> },
	Print(Expression),
	Return { keyword: Token, value: Option<Expression> },
	Var { name: Token, value: Option<Expression> },
	While { condition: Expression, body: Box<Statement> },
}