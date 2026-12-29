use crate::literal::Literal;
use std::cmp::PartialEq;
use std::fmt::Display;
use std::rc::Rc;
use colored::Colorize;

#[derive(Debug, Clone, PartialEq)]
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
	Identifier, String(Rc<Literal>), Number(Rc<Literal>),		// VAR "string" 0/0.0
	True, False, Null,											// povi no nale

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
	pub lexeme: Rc<String>,
	pub line: usize,
}

impl Display for Token {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "{}({}, {})", format!("{:?}", self.tokenType).yellow(), format!("'{}'", self.lexeme).green(), format!("{}", self.line).green())
	}
}

impl Token {
	pub fn new(tokenType: TokenType, lexeme: String, line: usize) -> Token {
		Token {
			tokenType,
			lexeme: Rc::new(lexeme),
			line,
		}
	}
}

pub type Id = u64;

#[derive(Debug, Clone)]
pub enum Expression {
	Assign { id: Id, name: Rc<Token>, value: Rc<Expression> },
	Binary { left: Rc<Expression>, operator: TokenType, right: Rc<Expression> },
	Call { callee: Rc<Expression>, arguments: Rc<Vec<Rc<Expression>>> },
	Grouping(Rc<Expression>),
	Literal(Rc<Literal>),
	Logical { left: Rc<Expression>, operator: TokenType, right: Rc<Expression> },
	Unary { operator: TokenType, right: Rc<Expression> },
	Variable { id: Id, name: Rc<Token> },
}

impl Display for Expression {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Expression::Assign { name, value, .. } => write!(f, "{}({}, {})", "Assign".yellow(), name, value),
			Expression::Binary { left, operator, right } => write!(f, "{}({}, {}, {})", "Binary".yellow(), left, format!("{:?}", operator).purple(), right),
			Expression::Call { callee, arguments } => write!(f, "{}({}, {})", "Call".yellow(), callee, arguments.iter().map(|a| format!("{}", a)).collect::<Vec<_>>().join(", ")),
			Expression::Grouping(expression) => write!(f, "{}({})", "Grouping".yellow(), expression),
			Expression::Literal(literal) => write!(f, "{}", literal),
			Expression::Logical { left, operator, right } => write!(f, "{}({}, {}, {})", "Logical".yellow(), left, format!("{:?}", operator).purple(), right),
			Expression::Unary { operator, right } => write!(f, "{}({}, {})", "Unary".yellow(), format!("{:?}", operator).purple(), right),
			Expression::Variable { name, .. } => write!(f, "{}({})", "Variable".yellow(), name),
		}
	}
}

#[derive(Debug, Clone)]
pub enum Statement {
	Block(Rc<Vec<Rc<Statement>>>),
	// Struct { name: Rc<Token>, fields: Rc<Vec<Rc<Statement>>> },
	Expression(Rc<Expression>),
	Function { name: Rc<Token>, parameters: Rc<Vec<Rc<String>>>, body: Rc<Vec<Rc<Statement>>> },
	If { condition: Rc<Expression>, thenBranch: Rc<Statement>, elseBranch: Option<Rc<Statement>> },
	Print(Rc<Expression>),
	Return { line: usize, value: Option<Rc<Expression>> },
	Var { name: Rc<Token>, value: Option<Rc<Expression>> },
	While { condition: Rc<Expression>, body: Rc<Statement> },
}

impl Display for Statement {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Statement::Block(statements) => write!(f, "{}({})", "Block".yellow(), format!("{}", statements.iter().map(|s| format!("{}", s)).collect::<Vec<_>>().join(", "))),
			Statement::Expression(expression) => write!(f, "{}", expression),
			Statement::Function { name, parameters, body } => write!(f, "{}({}, {}, {})", "Function".yellow(), name, parameters.iter().map(|s| format!("{}", s)).collect::<Vec<_>>().join(", "), body.iter().map(|s| format!("{}", s)).collect::<Vec<_>>().join(", ")),
			Statement::If { condition, thenBranch, elseBranch } => write!(f, "{}({}, {}, {})", "If".yellow(), condition, thenBranch, elseBranch.as_ref().map(|e| format!("{}", e)).unwrap_or("".to_string())),
			Statement::Print(expression) => write!(f, "{}({})", "Print".yellow(), expression),
			Statement::Return { value, .. } => write!(f, "{}({})", "Return".yellow(), value.as_ref().map(|e| format!("{}", e)).unwrap_or("".to_string())),
			Statement::Var { name, value } => write!(f, "{}({}, {})", "Var".yellow(), name, value.as_ref().map(|e| format!("{}", e)).unwrap_or("".to_string())),
			Statement::While { condition, body } => write!(f, "{}({}, {})", "While".yellow(), condition, body),
		}
	}
}
