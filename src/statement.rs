use crate::expression::Expression;
use crate::token::Token;

pub trait StatementVisitor<R> {
	fn visit(&mut self, stmt: &Statement) -> R;
}

#[derive(Debug, Clone)]
pub enum Statement {
	Block(Vec<Statement>),
	Expression(Box<Expression>),
	If { condition: Expression, thenBranch: Box<Statement>, elseBranch: Option<Box<Statement>> },
	Print(Box<Expression>),
	Var { name: Token, value: Box<Expression> },
	While { condition: Expression, body: Box<Statement> },
}

impl Statement {
	pub fn accept<R>(&self, visitor: &mut dyn StatementVisitor<R>) -> R {
		visitor.visit(self)
	}
}
