use std::cmp::Ordering;
use crate::callable::Callable;
use std::fmt::{Display, Formatter};
use std::ops::{Add, Div, Mul, Neg, Not, Sub};
use std::rc::Rc;
use colored::Colorize;

#[derive(Debug, Clone)]
pub enum Literal {
	String(Rc<String>),
	Integer(i64),
	Float(f64),
	Boolean(bool),
	Null,
	Callable(Rc<Callable>),
}

impl Display for Literal {
	fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
		match self {
			Literal::String(s) => write!(f, "{}", s.green()),
			Literal::Integer(i) => write!(f, "{}", format!("{}", i).green()),
			Literal::Float(fl) => write!(f, "{}", format!("{}", fl).green()),
			Literal::Boolean(b) => write!(f, "{}", format!("{}", if *b { "povi" } else { "no" }).green()),
			Literal::Null => write!(f, "{}", "nale".green()),
			Literal::Callable(c) => write!(f, "{}", c),
		}
	}
}

impl PartialEq for Literal {
	fn eq(&self, other: &Self) -> bool {
		match (self, other) {
			(Literal::String(l), Literal::String(r)) => l == r,
			
			(Literal::String(l), Literal::Integer(r)) => l.len() == ((*r) as usize),
			(Literal::Integer(l), Literal::String(r)) => ((*l) as usize) == r.len(),
			
			(Literal::Integer(l), Literal::Integer(r)) => l == r,
			(Literal::Float(l), Literal::Float(r)) => l == r,
			
			(Literal::Boolean(l), Literal::Boolean(r)) => l == r,
			(Literal::Null, Literal::Null) => true,
			
			(Literal::Callable(l), Literal::Callable(r)) => l == r,
			
			(_, _) => false,
		}
	}
}

impl PartialOrd for Literal {
	fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
		match (self, other) {
			(Literal::String(l), Literal::String(r)) => l.partial_cmp(r),
			
			(Literal::String(l), Literal::Integer(r)) => l.len().partial_cmp(&((*r) as usize)),
			(Literal::Integer(l), Literal::String(r)) => ((*l) as usize).partial_cmp(&r.len()),
			
			(Literal::Integer(l), Literal::Integer(r)) => l.partial_cmp(r),
			(Literal::Float(l), Literal::Float(r)) => l.partial_cmp(r),
			(Literal::Integer(l), Literal::Float(r)) => (*l as f64).partial_cmp(r),
			(Literal::Float(l), Literal::Integer(r)) => l.partial_cmp(&(*r as f64)),
			
			(Literal::Boolean(l), Literal::Boolean(r)) => l.partial_cmp(r),
			
			(Literal::Callable(l), Literal::Callable(r)) => l.partial_cmp(r),
			
			(_, _) => None,
		}
	}
}

impl Add for Literal {
	type Output = Literal;
	fn add(self, other: Literal) -> Literal {
		match (self, other) {
			(Literal::String(l), Literal::String(r)) => Literal::String(Rc::new(format!("{}{}", l, r))),
			
			(Literal::String(l), Literal::Integer(r)) => Literal::String(Rc::new(format!("{}{}", l, r))),
			(Literal::Integer(l), Literal::String(r)) => Literal::String(Rc::new(format!("{}{}", l, r))),
			
			(Literal::String(l), Literal::Float(r)) => Literal::String(Rc::new(format!("{}{}", l, r))),
			(Literal::Float(l), Literal::String(r)) => Literal::String(Rc::new(format!("{}{}", l, r))),
			
			(Literal::String(l), Literal::Boolean(r)) => Literal::String(Rc::new(format!("{}{}", l, r))),
			(Literal::Boolean(l), Literal::String(r)) => Literal::String(Rc::new(format!("{}{}", l, r))),
			
			(Literal::Integer(l), Literal::Integer(r)) => Literal::Integer(l.overflowing_add(r).0),
			(Literal::Float(l), Literal::Float(r)) => Literal::Float(l + r),
			(Literal::Integer(l), Literal::Float(r)) => Literal::Float((l as f64) + r),
			(Literal::Float(l), Literal::Integer(r)) => Literal::Float(l + (r as f64)),
			
			(Literal::String(l), Literal::Callable(r)) => Literal::String(Rc::new(format!("{}{}", l, r))),
			(Literal::Callable(l), Literal::String(r)) => Literal::String(Rc::new(format!("{}{}", l, r))),
			
			(_, _) => Literal::Null,
		}
	}
}

impl Sub for Literal {
	type Output = Literal;
	
	fn sub(self, other: Self) -> Literal {
		match (self, other) {
			(Literal::Integer(l), Literal::Integer(r)) => Literal::Integer(l.overflowing_sub(r).0),
			(Literal::Float(l), Literal::Float(r)) => Literal::Float(l - r),
			(Literal::Integer(l), Literal::Float(r)) => Literal::Float((l as f64) - r),
			(Literal::Float(l), Literal::Integer(r)) => Literal::Float(l - (r as f64)),
			(_, _) => Literal::Null,
		}
	}
}

impl Div for Literal {
	type Output = Literal;
	fn div(self, other: Self) -> Literal {
		match (self, other) {
			(Literal::Integer(l), Literal::Integer(r)) => Literal::Integer(l.overflowing_div(r).0),
			(Literal::Float(l), Literal::Float(r)) => Literal::Float(l / r),
			(Literal::Integer(l), Literal::Float(r)) => Literal::Float((l as f64) / r),
			(Literal::Float(l), Literal::Integer(r)) => Literal::Float(l / (r as f64)),
			(_, _) => Literal::Null,
		}
	}
}

impl Mul for Literal {
	type Output = Literal;
	fn mul(self, other: Self) -> Literal {
		match (self, other) {
			(Literal::Integer(l), Literal::Integer(r)) => Literal::Integer(l.overflowing_mul(r).0),
			(Literal::Float(l), Literal::Float(r)) => Literal::Float(l * r),
			(Literal::Integer(l), Literal::Float(r)) => Literal::Float((l as f64) * r),
			(Literal::Float(l), Literal::Integer(r)) => Literal::Float(l * (r as f64)),
			(_, _) => Literal::Null,
		}
	}
}

impl Neg for Literal {
	type Output = Literal;
	fn neg(self) -> Literal {
		match self {
			Literal::Integer(i) => Literal::Integer(-i),
			Literal::Float(f) => Literal::Float(-f),
			_ => Literal::Null,
		}
	}
}

impl Not for Literal {
	type Output = Literal;
	
	fn not(self) -> Literal {
		match self {
			Literal::Boolean(b) => Literal::Boolean(!b),
			_ => Literal::Null,
		}
	}
}
