use std::fmt::Debug;
use crate::token::{Literal, Token};

pub trait ExpressionVisitor<R> {
	fn visit(&self, expr: &Expression) -> R;
}

#[derive(Debug, Clone)]
pub enum Expression {
	Binary { left: Box<Expression>, operator: Token, right: Box<Expression> },
	Grouping(Box<Expression>),
	Literal(Literal),
	Unary { operator: Token, right: Box<Expression> },
}

impl Expression {
	pub fn accept<R>(&self, visitor: &impl ExpressionVisitor<R>) -> R {
		visitor.visit(self)
	}
}
