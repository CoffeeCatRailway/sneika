use std::fmt::Debug;
use crate::token::{Literal, Token};

pub trait ExpressionVisitor<R> {
	fn visit(&mut self, expr: &Expression) -> R;
}

#[derive(Debug, Clone)]
pub enum Expression {
	Assign { name: Token, value: Box<Expression> },
	Binary { left: Box<Expression>, operator: Token, right: Box<Expression> },
	Grouping(Box<Expression>),
	Literal(Literal),
	Logical { left: Box<Expression>, operator: Token, right: Box<Expression> },
	Unary { operator: Token, right: Box<Expression> },
	Variable(Token),
}

impl Expression {
	pub fn accept<R>(&self, visitor: &mut impl ExpressionVisitor<R>) -> R {
		visitor.visit(self)
	}
}
