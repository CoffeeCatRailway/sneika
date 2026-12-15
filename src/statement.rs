use crate::expression::Expression;
use crate::token::Token;

pub trait StatementVisitor<R> {
	fn visit(&mut self, stmt: &Statement) -> R;
}

#[derive(Debug, Clone)]
pub enum Statement {
	Block(Vec<Statement>),
	Expression(Box<Expression>),
	Print(Box<Expression>),
	Var { name: Token, value: Box<Expression> },
}

impl Statement {
	pub fn accept<R>(&self, visitor: &mut dyn StatementVisitor<R>) -> R {
		visitor.visit(self)
	}
}
