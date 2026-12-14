use std::fmt::Debug;
use crate::container::AnyContainer;
use crate::token::Token;

pub trait Visitor<R> {
	fn visitExpr(&self, expr: &Expression) -> R;
}

#[derive(Debug)]
pub enum Expression {
	Binary { left: Box<Expression>, operator: Token, right: Box<Expression> },
	Grouping { expression: Box<Expression> },
	Literal { value: AnyContainer },
	Unary { operator: Token, right: Box<Expression> },
}

impl Expression {
	pub fn accept<R>(&self, visitor: &impl Visitor<R>) -> R {
		visitor.visitExpr(self)
	}
}
