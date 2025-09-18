use std::collections::HashMap;

use crate::ast::{self, AstVisitor, Container, ContainerIter, DataObject, nil, number, text};

#[derive(Debug)]
pub struct LispError {}

pub struct LispInterpreter<'a> {
    result: Option<Container>,

    parent: Option<&'a LispInterpreter<'a>>,
    functions: HashMap<String, fn(&LispInterpreter, Container) -> Result<Container, LispError>>,
    bindings: HashMap<String, Container>,
}

impl<'a> LispInterpreter<'a> {
    pub fn new(parent: Option<&'a LispInterpreter<'a>>) -> Self {
        let mut ret = LispInterpreter {
            result: None,
            parent,
            functions: HashMap::new(),
            bindings: HashMap::new(),
        };
        ret.insert_function("+".to_string(), global_op_plus);
        ret
    }

    pub fn get_binding(&self, name: &str) -> Option<&Container> {
        self.bindings
            .get(name)
            .or_else(|| self.parent.and_then(|p| p.get_binding(name)))
    }

    pub fn insert_binding(&mut self, name: String, value: Container) {
        self.bindings.insert(name, value);
    }

    pub fn get_function(
        &self,
        name: &str,
    ) -> Option<&fn(&LispInterpreter, Container) -> Result<Container, LispError>> {
        self.functions
            .get(name)
            .or_else(|| self.parent.and_then(|p| p.get_function(name)))
    }

    pub fn insert_function(
        &mut self,
        name: String,
        func: fn(&LispInterpreter, Container) -> Result<Container, LispError>,
    ) {
        self.functions.insert(name, func);
    }

    pub fn result(&self) -> Option<&Container> {
        self.result.as_ref()
    }
}

fn eval_s_exp(env: &LispInterpreter, param: Container) -> Result<Container, LispError> {
    let mut child_env = LispInterpreter::new(Some(env));
    param.visit(&mut child_env).unwrap();
    return Ok(child_env.result.unwrap());
}

fn global_op_plus(env: &LispInterpreter, param: Container) -> Result<Container, LispError> {
    let result = ContainerIter::new(param).fold(number(0), |mut acc, item| match *item.borrow() {
        DataObject::Number(_) => {
            plus(&mut acc, &item).unwrap(); // TODO
            acc
        }
        DataObject::Cons(_) => {
            let val = eval_s_exp(env, item.clone()).unwrap();
            plus(&mut acc, &val).unwrap(); // TODO
            acc
        }
        _ => {
            todo!();
        }
    });
    return Ok(result);
}

pub fn plus(acc: &mut Container, other: &Container) -> Result<(), LispError> {
    let mut a = acc.borrow_mut();
    match std::ops::DerefMut::deref_mut(&mut a) {
        DataObject::Number(acc_nr) => match *other.borrow() {
            DataObject::Number(other_nr) => {
                *acc_nr = *acc_nr + other_nr;
                Ok(())
            }
            _ => Err(LispError {}),
        },
        _ => Err(LispError {}),
    }
}

impl<'a> AstVisitor for LispInterpreter<'a> {
    fn visit_number(&mut self, nr: i64) -> Result<(), crate::Error> {
        self.result = Some(number(nr));
        Ok(())
    }

    fn visit_text(&mut self, txt: &str) -> Result<(), crate::Error> {
        self.result = Some(text(txt.to_string()));
        Ok(())
    }

    fn visit_symbol(&mut self, sym: &str) -> Result<(), crate::Error> {
        todo!()
    }

    fn visit_cons(&mut self, cons: &ast::Cons) -> Result<(), crate::Error> {
        let car = cons.car();
        let a = car.borrow();
        match std::ops::Deref::deref(&a) {
            ast::DataObject::Symbol(sym) => {
                let fun = self.get_function(sym);
                match fun {
                    Some(f) => f(&self, cons.cdr()),
                    None => todo!(), // Not found error
                }
            }
            _ => {
                println!("Err: {:?}", a);
                todo!()
            }
        }
        .map(|r| {
            self.result = Some(r);
            ()
        })
        .map_err(|e| crate::Error::LispRuntime()) // TODO: Forward error...
    }

    fn visit_nil(&mut self) -> Result<(), crate::Error> {
        self.result = Some(nil());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::ast::{cons, symbol};

    use super::*;

    #[test]
    fn test_interpret_number() {
        let mut dut = LispInterpreter::new(None);
        let ast = number(1);
        ast.visit(&mut dut).unwrap();
        assert_eq!(dut.result, Some(number(1)));
    }

    #[test]
    fn test_interpret_text() {
        let mut dut = LispInterpreter::new(None);
        let ast = text("txt".to_string());
        ast.visit(&mut dut).unwrap();
        assert_eq!(dut.result, Some(text("txt".to_string())));
    }

    #[test]
    fn test_interpret_nil() {
        let mut dut = LispInterpreter::new(None);
        let ast = nil();
        ast.visit(&mut dut).unwrap();
        assert_eq!(dut.result, Some(nil()));
    }

    #[test]
    fn test_interpret_cons() {
        let mut dut = LispInterpreter::new(None);
        let ast = cons(
            symbol("+".to_string()),
            cons(number(1), cons(number(2), nil())),
        );

        ast.visit(&mut dut).unwrap();
        assert!(dut.result.is_some());
        let result = dut.result.unwrap();
        assert!(matches!(*result.borrow(), DataObject::Number(3)))
    }

    #[test]
    fn test_plus() {
        let mut a = number(10);
        let b = number(20);
        let result = plus(&mut a, &b);
        assert!(result.is_ok());
        assert_eq!(a, number(30));
    }

    #[test]
    fn test_plus_err() {
        let mut a = number(10);
        let b = nil();
        let result = plus(&mut a, &b);
        assert!(result.is_err());
        assert_eq!(a, number(10));
    }
}
