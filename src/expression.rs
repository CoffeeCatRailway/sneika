use crate::literal::Literal;
use crate::token::Token;
use std::fmt::Debug;
use crate::SneikaError;

pub trait ExpressionVisitor<R> {
	fn visit(&mut self, expr: &Expression) -> Result<R, SneikaError>;
}

#[derive(Debug, Clone)]
pub enum Expression {
	Assign { name: Token, value: Box<Expression> },
	Binary { left: Box<Expression>, operator: Token, right: Box<Expression> },
	Call { callee: Box<Expression>, paren: Token, arguments: Vec<Expression> },
	Grouping(Box<Expression>),
	Literal(Literal),
	Logical { left: Box<Expression>, operator: Token, right: Box<Expression> },
	Unary { operator: Token, right: Box<Expression> },
	Variable(Token),
}

impl Expression {
	pub fn accept<R>(&self, visitor: &mut impl ExpressionVisitor<R>) -> Result<R, SneikaError> {
		visitor.visit(self)
	}
}
