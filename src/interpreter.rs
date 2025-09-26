use std::{cell::RefCell, collections::HashMap, rc::Rc};

use crate::{
    Error,
    ast::{self, AstVisitor, Container, ContainerIter, DataObject, nil, number, text},
};

#[derive(Debug)]
pub enum ErrorType {
    ExpectedType(&'static str),
    FooBar,
    InterpreterError(&'static str),
}

#[derive(Debug)]
pub struct LispError {
    typ: ErrorType,
}

impl LispError {
    fn expected_type(expected: &'static str) -> LispError {
        LispError {
            typ: ErrorType::ExpectedType(expected),
        }
    }

    fn foo_bar() -> LispError {
        LispError {
            typ: ErrorType::FooBar,
        }
    }

    fn interpreter_error(msg: &'static str) -> LispError {
        LispError {
            typ: ErrorType::InterpreterError(msg),
        }
    }
}

struct EnvironmentInner {
    parent: Option<Environment>,
    functions: HashMap<String, Rc<dyn Fn(&Environment, Container) -> Result<Container, LispError>>>, // TODO: Environment and Container as ref??
    bindings: HashMap<String, Container>,
}

#[derive(Clone)]
pub struct Environment(Rc<RefCell<EnvironmentInner>>);

impl Environment {
    pub fn new(parent: Option<Environment>) -> Self {
        let ret = EnvironmentInner {
            parent,
            functions: HashMap::new(),
            bindings: HashMap::new(),
        };
        Environment(Rc::new(RefCell::new(ret)))
    }

    pub fn new_root() -> Environment {
        let ret = Self::new(None);
        ret.insert_function("+".to_string(), Rc::new(|e, p| global_op_plus(e, p)));
        ret.insert_function("defvar".to_string(), Rc::new(global_op_defvar));
        ret.insert_function("defun".to_string(), Rc::new(global_op_defun));
        ret
    }

    pub fn get_binding(&self, name: &str) -> Option<Container> {
        let inner = self.0.borrow();
        inner.bindings.get(name).map(|x| x.clone()).or_else(|| {
            inner
                .parent
                .as_ref()
                .and_then(|p| p.get_binding(name).clone())
        })
    }

    pub fn insert_binding(&self, name: String, value: Container) {
        self.0.borrow_mut().bindings.insert(name, value);
    }

    pub fn get_function(
        &self,
        name: &str,
    ) -> Result<Rc<dyn Fn(&Environment, Container) -> Result<Container, LispError>>, LispError>
    {
        let inner = self.0.borrow();
        match inner.functions.get(name) {
            Some(fun) => Ok(fun.clone()),
            None => match &inner.parent {
                Some(p) => p.get_function(name),
                None => Err(LispError::foo_bar()),
            },
        }
    }

    pub fn insert_function(
        &self,
        name: String,
        func: Rc<dyn Fn(&Environment, Container) -> Result<Container, LispError>>,
    ) {
        self.0.borrow_mut().functions.insert(name, func);
    }

    pub fn get_root(&self) -> Environment {
        let inner = self.0.borrow();
        match inner.parent.as_ref() {
            Some(parent) => parent.get_root(),
            None => self.clone(),
        }
    }
}

struct LispInterpreter {
    environment: Environment,
    result: Option<Container>,
}

impl LispInterpreter {
    pub fn new(environment: Environment) -> Self {
        LispInterpreter {
            result: None,
            environment,
        }
    }
}

pub fn eval_s_exp(env: &Environment, param: &Container) -> Result<Container, LispError> {
    let mut interp = LispInterpreter::new(env.clone());
    param.visit(&mut interp).map_err(|e| match e {
        Error::LispRuntime(lisp_error) => lisp_error,
        _ => panic!("This should not happen"), // TODO: Fixme, consider using a better error type for the visit mehtod.
    })?;

    match interp.result {
        Some(r) => Ok(r),
        None => Err(LispError::interpreter_error(
            "eval_s_exp did not produce an result",
        )),
    }
}

fn global_op_plus(env: &Environment, param: Container) -> Result<Container, LispError> {
    let result =
        ContainerIter::new(param).fold(Ok(number(0)), |mut acc, item| match *item.borrow() {
            DataObject::Number(_) => {
                plus(&mut acc.as_mut().unwrap(), &item).unwrap(); // TODO
                acc
            }
            DataObject::Cons(_) => {
                let val = eval_s_exp(env, &item).unwrap();
                plus(&mut acc.as_mut().unwrap(), &val).unwrap(); // TODO
                acc
            }
            DataObject::Symbol(_) => {
                let val = eval_s_exp(env, &item).unwrap();
                plus(&mut acc.as_mut().unwrap(), &val).unwrap(); // TODO
                acc
            }
            _ => Err(LispError::expected_type(DataObject::variant_name_number())),
        });
    return result;
}

fn global_op_defvar(env: &Environment, param: Container) -> Result<Container, LispError> {
    // (defvar name optional-init-value)
    let car = param.car();
    let a = car.borrow();
    let name = match std::ops::Deref::deref(&a) {
        DataObject::Symbol(sym) => sym.clone(),
        _ => return Err(LispError::expected_type(DataObject::variant_name_symbol())),
    };

    let init_val = param.cdr().car();

    env.insert_binding(name, init_val.clone());

    return Ok(init_val);
}

fn global_op_defun(env: &Environment, param: Container) -> Result<Container, LispError> {
    // (defun fun-name (param list) "Optional Doc String" (body-expression))

    let car = param.car();
    let a = car.borrow();
    let name = match std::ops::Deref::deref(&a) {
        DataObject::Symbol(sym) => sym.clone(),
        _ => return Err(LispError::expected_type(DataObject::variant_name_symbol())),
    };

    let param = param.cdr();
    let car = param.car();

    let args = car.clone();

    let mut param = param.cdr();
    let car = param.car();
    let a = car.borrow();
    let doc = match std::ops::Deref::deref(&a) {
        DataObject::Text(_) => Some(a),
        _ => None,
    };

    if doc.is_some() {
        param = param.cdr();
    }
    let car = param.car();
    let body = car;

    let runner = move |env: &Environment, param_values: Container| {
        let fun_env = Environment::new(Some(env.clone()));

        ContainerIter::new(args.clone())
            .zip(ContainerIter::new(param_values))
            .for_each(|(n, v)| {
                let a = n.borrow();
                match std::ops::Deref::deref(&a) {
                    DataObject::Symbol(n) => fun_env.insert_binding(n.clone(), v),
                    _ => todo!(),
                }
            });

        eval_s_exp(&fun_env, &body)
    };

    env.insert_function(name, Rc::new(runner));

    return Ok(nil());
}

pub fn plus(acc: &mut Container, other: &Container) -> Result<(), LispError> {
    let mut a = acc.borrow_mut();
    match std::ops::DerefMut::deref_mut(&mut a) {
        DataObject::Number(acc_nr) => match *other.borrow() {
            DataObject::Number(other_nr) => {
                *acc_nr = *acc_nr + other_nr;
                Ok(())
            }
            _ => Err(LispError::expected_type(DataObject::variant_name_number())),
        },
        _ => Err(LispError::expected_type(DataObject::variant_name_number())),
    }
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
        self.result = self.environment.get_binding(sym);
        Ok(())
    }

    fn visit_cons(&mut self, cons: &ast::Cons) -> Result<(), crate::Error> {
        let car = cons.car();
        let a = car.borrow();
        match std::ops::Deref::deref(&a) {
            ast::DataObject::Symbol(sym) => {
                let fun = self.environment.get_function(sym);
                match fun {
                    Ok(f) => f(&mut self.environment, cons.cdr()),
                    Err(_) => todo!(), // Not found error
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
        .map_err(|e| crate::Error::LispRuntime(e))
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
        let mut dut = LispInterpreter::new(Environment::new_root());
        let ast = number(1);
        ast.visit(&mut dut).unwrap();
        assert_eq!(dut.result, Some(number(1)));
    }

    #[test]
    fn test_interpret_text() {
        let mut dut = LispInterpreter::new(Environment::new_root());
        let ast = text("txt".to_string());
        ast.visit(&mut dut).unwrap();
        assert_eq!(dut.result, Some(text("txt".to_string())));
    }

    #[test]
    fn test_interpret_nil() {
        let mut dut = LispInterpreter::new(Environment::new_root());
        let ast = nil();
        ast.visit(&mut dut).unwrap();
        assert_eq!(dut.result, Some(nil()));
    }

    #[test]
    fn test_interpret_cons() {
        let mut dut = LispInterpreter::new(Environment::new_root());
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
    fn test_defvar() {
        let mut dut = LispInterpreter::new(Environment::new_root());
        let ast = cons(
            symbol("defvar".to_string()),
            cons(symbol("x".to_string()), cons(number(42), nil())),
        );

        ast.visit(&mut dut).unwrap();
        assert!(dut.result.is_some());
        let result = dut.result.unwrap();
        assert!(matches!(*result.borrow(), DataObject::Number(42)));

        // Verify the binding was created
        let env = dut.environment;
        let binding = env.get_binding("x");
        assert!(binding.is_some());
        let binding_val = binding.unwrap();
        assert!(matches!(*binding_val.borrow(), DataObject::Number(42)));
    }

    #[test]
    fn test_defun() {
        let mut dut = LispInterpreter::new(Environment::new_root());
        let ast = cons(
            symbol("defun".to_string()),
            cons(
                symbol("add".to_string()),
                cons(
                    cons(
                        symbol("a".to_string()),
                        cons(symbol("b".to_string()), nil()),
                    ),
                    cons(
                        cons(
                            symbol("+".to_string()),
                            cons(
                                symbol("a".to_string()),
                                cons(symbol("b".to_string()), nil()),
                            ),
                        ),
                        nil(),
                    ),
                ),
            ),
        );

        ast.visit(&mut dut).unwrap();

        // Verify the function was defined
        let env = dut.environment;
        let fun = env.get_function("add");
        assert!(fun.is_ok());

        // Test the defined function
        let test_ast = cons(
            symbol("add".to_string()),
            cons(number(1), cons(number(2), nil())),
        );
        let result = eval_s_exp(&env, &test_ast).unwrap();
        assert!(matches!(*result.borrow(), DataObject::Number(3)));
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
