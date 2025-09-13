use std::collections::HashMap;

use crate::ast::{self, AstVisitor, Container, ContainerIter, DataObject, nil, number, text};

pub struct LispError {}

pub struct LispInterpreter {
    pub result: Option<Container>,

    pub functions: HashMap<String, fn(Container) -> Result<Container, LispError>>,
}

impl LispInterpreter {
    pub fn new() -> Self {
        let mut fun: HashMap<String, fn(Container) -> Result<Container, LispError>> =
            HashMap::new();
        fun.insert("+".to_string(), global_op_plus);

        LispInterpreter {
            result: None,
            functions: fun,
        }
    }
}

fn global_op_plus(param: Container) -> Result<Container, LispError> {
    let nr = ContainerIter::new(param).fold(0, |acc, item| match *item.borrow() {
        DataObject::Number(nr) => acc + nr,
        _ => {
            println!("{:?}", item);
            todo!()
            // Argument type not supported for function +
        }
    });
    Ok(number(nr))
}

impl AstVisitor for LispInterpreter {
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
                let fun = self.functions.get(sym);
                match fun {
                    Some(f) => f(cons.cdr()),
                    None => todo!(), // Not found error
                }
            }
            _ => todo!(),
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
        let mut dut = LispInterpreter::new();
        let ast = number(1);
        ast.visit(&mut dut).unwrap();
        assert_eq!(dut.result, Some(number(1)));
    }

    #[test]
    fn test_interpret_text() {
        let mut dut = LispInterpreter::new();
        let ast = text("txt".to_string());
        ast.visit(&mut dut).unwrap();
        assert_eq!(dut.result, Some(text("txt".to_string())));
    }

    #[test]
    fn test_interpret_nil() {
        let mut dut = LispInterpreter::new();
        let ast = nil();
        ast.visit(&mut dut).unwrap();
        assert_eq!(dut.result, Some(nil()));
    }

    #[test]
    fn test_interpret_cons() {
        let mut dut = LispInterpreter::new();
        let ast = cons(
            symbol("+".to_string()),
            cons(number(1), cons(number(2), nil())),
        );

        ast.visit(&mut dut).unwrap();
        assert!(dut.result.is_some());
        let result = dut.result.unwrap();
        println!("{:?}", result);
        assert!(matches!(*result.borrow(), DataObject::Number(3)))
    }
}
