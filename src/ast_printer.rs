// use crate::expression::{Expression, ExpressionVisitor};
// 
// pub struct AstPrinter;
// 
// impl AstPrinter {
// 	pub fn print(&mut self, expr: &Expression) -> String {
// 		expr.accept(self)
// 	}
// 	
// 	fn parenthesize(&mut self, name: &str, exprs: &[&Expression]) -> String {
// 		let mut str = format!("({}", name).to_string();
// 		
// 		for expr in exprs {
// 			str += " ";
// 			str += &expr.accept::<String>(self);
// 		}
// 		
// 		str + ")"
// 	}
// }
// 
// impl ExpressionVisitor<String> for AstPrinter {
// 	fn visit(&mut self, expr: &Expression) -> String {
// 		match expr {
// 			Expression::Assign { name, value } => self.parenthesize(name.lexeme.as_str(), &[value]),
// 			Expression::Binary { left, operator, right } => self.parenthesize(operator.lexeme.as_str(), &[left, right]),
// 			Expression::Grouping(expression) => self.parenthesize("group", &[expression]),
// 			Expression::Literal(value) => format!("{:?}-{:?}", value, std::any::type_name_of_val(value)),
// 			Expression::Logical { left, operator, right } => self.parenthesize(operator.lexeme.as_str(), &[left, right]),
// 			Expression::Unary { operator, right } => self.parenthesize(operator.lexeme.as_str(), &[right]),
// 			Expression::Variable(token) => format!("{}", token.lexeme),
// 		}
// 	}
// }
