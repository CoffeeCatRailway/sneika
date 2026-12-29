use std::collections::HashMap;
use std::rc::Rc;
use crate::error::{SneikaError, SneikaResult};
use crate::token::{Expression, Id, Statement, Token};

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum FunctionType {
    None,
    Function,
}

pub type Depth = u64;

pub fn resolve(statements: &Vec<Rc<Statement>>) -> SneikaResult<HashMap<Id, Depth>> {
    let mut resolver = Resolver::new();
    resolver.resolve(statements)
}

struct Resolver {
    scopes: Vec<HashMap<Rc<String>, bool>>,
    idToDepth: HashMap<Id, Depth>,
    currentFunction: FunctionType,
}

impl Resolver {
    fn new() -> Resolver {
        Resolver {
            scopes: Vec::new(),
            idToDepth: HashMap::new(),
            currentFunction: FunctionType::None,
        }
    }
    
    fn resolve(&mut self, statements: &Vec<Rc<Statement>>) -> SneikaResult<HashMap<Id, Depth>> {
        self.resolveStatements(statements)?;
        Ok(std::mem::take(&mut self.idToDepth))
    }
    
    fn resolveStatements(&mut self, statements: &Vec<Rc<Statement>>) -> SneikaResult<()> {
        for statement in statements.iter() {
            self.resolveStatement(statement)?;
        }
        Ok(())
    }
    
    fn resolveStatement(&mut self, statement: &Statement) -> SneikaResult<()> {
        match statement {
            Statement::Block(statements) => {
                self.beginScope();
                self.resolveStatements(statements)?;
                self.endScope();
            },
            Statement::Expression(expression) => self.resolveExpression(expression)?,
            Statement::Function { name, parameters, body } => {
                self.declare(&name.lexeme);
                self.define(&name.lexeme);
                
                let enclosingFunction = self.currentFunction;
                self.currentFunction = FunctionType::Function;
                
                self.beginScope();
                for param in parameters.iter() {
                    self.declare(param);
                    self.define(param);
                }
                self.resolveStatements(body)?;
                self.endScope();
                
                self.currentFunction = enclosingFunction;
            },
            Statement::If { condition, thenBranch, elseBranch } => {
                self.resolveExpression(condition)?;
                self.resolveStatement(thenBranch)?;
                if let Some(elseBranch) = elseBranch {
                    self.resolveStatement(elseBranch)?;
                }
            },
            Statement::Print(expression) => self.resolveExpression(expression)?,
            Statement::Return { line, value } => {
                if self.currentFunction == FunctionType::None {
                    return Err(SneikaError::Resolver(Some(*line), "Can't return outside of a function.".to_string()));
                }
                if let Some(value) = value {
                    self.resolveExpression(value)?;
                }
            },
            Statement::Var { name, value } => {
                self.declare(&name.lexeme);
                self.define(&name.lexeme);
                if let Some(value) = value {
                    self.resolveExpression(value)?;
                }
            },
            Statement::While { condition, body } => {
                self.resolveExpression(condition)?;
                self.resolveStatement(body)?;
            },
        }
        Ok(())
    }
    
    fn resolveExpression(&mut self, expression: &Expression) -> SneikaResult<()> {
        match expression {
            Expression::Assign { id, name, value } => {
                self.resolveExpression(value)?;
                self.resolveLocal(*id, name);
            },
            Expression::Binary { left, right, .. } => {
                self.resolveExpression(left)?;
                self.resolveExpression(right)?;
            },
            Expression::Call { callee, arguments, .. } => {
                self.resolveExpression(callee)?;
                for argument in arguments.iter() {
                    self.resolveExpression(argument)?;
                }
            },
            Expression::Grouping(expression) => self.resolveExpression(expression)?,
            Expression::Literal(_) => {},
            Expression::Logical { left, right, .. } => {
                self.resolveExpression(left)?;
                self.resolveExpression(right)?;
            },
            Expression::Unary { right, .. } => self.resolveExpression(right)?,
            Expression::Variable { id, name } => {
                if let Some(scope) = self.scopes.last() {
                    if !(*scope.get(&name.lexeme).unwrap_or(&true)) {
                        return Err(SneikaError::Resolver(Some(name.line), "Can't read local variable in it's own initializer.".to_string()));
                    }
                }
                self.resolveLocal(*id, name);
            },
        }
        Ok(())
    }
    
    fn beginScope(&mut self) {
        self.scopes.push(HashMap::new());
    }
    
    fn endScope(&mut self) {
        self.scopes.pop();
    }
    
    fn declare(&mut self, name: &Rc<String>) {
        self.scopes.last_mut().map(|m| m.insert(name.clone(), false));
    }
    
    fn define(&mut self, name: &Rc<String>) {
        self.scopes.last_mut().map(|m| m.insert(name.clone(), true));
    }
    
    fn resolveLocal(&mut self, id: Id, name: &Token) {
        self.scopes.iter_mut().rev().enumerate()
            .find(|(_, scope)| scope.contains_key(&name.lexeme))
            .map(|(depth, _)| (id, depth as Depth))
            .map(|(id, depth)| self.idToDepth.insert(id, depth));
    }
}
