use crate::expression::Expression;
use crate::SneikaError;
use crate::token::Token;

pub trait StatementVisitor<R> {
	fn visit(&mut self, stmt: &Statement) -> Result<R, SneikaError>;
}

#[derive(Debug, Clone)]
pub enum Statement {
	Block(Vec<Statement>),
	Expression(Box<Expression>),
	Function { name: Token, parameters: Vec<Token>, body: Vec<Statement> },
	If { condition: Expression, thenBranch: Box<Statement>, elseBranch: Option<Box<Statement>> },
	Print(Expression),
	Var { name: Token, value: Expression },
	While { condition: Expression, body: Box<Statement> },
}

impl Statement {
	pub fn accept<R>(&self, visitor: &mut dyn StatementVisitor<R>) -> Result<R, SneikaError> {
		visitor.visit(self)
	}
}
