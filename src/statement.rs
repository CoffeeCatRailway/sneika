use crate::expression::Expression;

pub trait StatementVisitor<R> {
	fn visit(&self, stmt: &Statement) -> R;
}

#[derive(Debug, Clone)]
pub enum Statement {
	Expression(Box<Expression>),
	Print(Box<Expression>),
}

impl Statement {
	pub fn accept<R>(&self, visitor: &dyn StatementVisitor<R>) -> R {
		visitor.visit(self)
	}
}
