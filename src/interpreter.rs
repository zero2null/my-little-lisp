use std::{cell::RefCell, collections::HashMap, rc::Rc};

use crate::ast::{
    self, AstVisitor, Container, DataObject, float, nil, number, return_from, symbol, text,
};

#[derive(Debug)]
pub enum ErrorType {
    ExpectedType(&'static str),
    ExpectedExpression(),
    ExpectedParamerter(),
    FunctionNotFound(String),
    BindingNotFound(String),
    FooBar,
    InterpreterError(&'static str),
}

#[derive(Debug)]
pub struct LispError {
    _typ: ErrorType,
}

impl LispError {
    fn expected_type(expected: &'static str) -> LispError {
        LispError {
            _typ: ErrorType::ExpectedType(expected),
        }
    }

    fn expected_expression() -> LispError {
        LispError {
            _typ: ErrorType::ExpectedExpression(),
        }
    }

    fn expected_parameter() -> LispError {
        LispError {
            _typ: ErrorType::ExpectedParamerter(),
        }
    }

    fn function_not_found(name: String) -> LispError {
        LispError {
            _typ: ErrorType::FunctionNotFound(name),
        }
    }

    fn binding_not_found(name: String) -> LispError {
        LispError {
            _typ: ErrorType::BindingNotFound(name),
        }
    }

    fn foo_bar() -> LispError {
        LispError {
            _typ: ErrorType::FooBar,
        }
    }

    fn interpreter_error(msg: &'static str) -> LispError {
        LispError {
            _typ: ErrorType::InterpreterError(msg),
        }
    }
}

struct EnvironmentInner {
    parent: Option<Environment>,
    functions:
        HashMap<String, Rc<dyn Fn(&Environment, &str, Container) -> Result<Container, LispError>>>,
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
        ret.insert_function(
            "+".to_string(),
            Rc::new(|env, _namen, args| global_op_plus(env, args)),
        );
        ret.insert_function(
            "<".to_string(),
            Rc::new(|env, symbol, args| global_op_comparisons(env, symbol, args, lt)),
        );
        ret.insert_function(
            ">".to_string(),
            Rc::new(|env, symbol, args| global_op_comparisons(env, symbol, args, gt)),
        );
        ret.insert_function("defvar".to_string(), Rc::new(global_op_defvar));
        ret.insert_function("defun".to_string(), Rc::new(global_op_defun));
        ret.insert_function("return-from".to_string(), Rc::new(global_op_return_from));
        ret.insert_function("let".to_string(), Rc::new(global_op_let));
        ret.insert_function("progn".to_string(), Rc::new(global_op_progn));
        ret.insert_function("if".to_string(), Rc::new(global_op_if));
        ret.insert_function("loop".to_string(), Rc::new(global_op_loop));

        ret.insert_binding("t".to_string(), symbol("t".to_string()));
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
    ) -> Result<Rc<dyn Fn(&Environment, &str, Container) -> Result<Container, LispError>>, LispError>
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
        func: Rc<dyn Fn(&Environment, &str, Container) -> Result<Container, LispError>>,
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
    param.visit(&mut interp)?;

    match interp.result {
        Some(r) => Ok(r),
        None => Err(LispError::interpreter_error(
            "eval_s_exp did not produce an result",
        )),
    }
}

fn eval_progn_body(env: &Environment, param: &Container) -> Result<Container, LispError> {
    let mut result = None;
    let mut body_iter = param.clone().iter();
    loop {
        match body_iter.next() {
            Some(expr) => {
                result = Some(eval_s_exp(env, &expr)?);
                if matches!(
                    *result.as_ref().unwrap().borrow(),
                    DataObject::ReturnFrom(_, _)
                ) {
                    break;
                }
            }
            None => break,
        }
    }
    match result {
        Some(r) => Ok(r),
        None => Ok(nil()),
    }
}

fn global_op_plus(env: &Environment, param: Container) -> Result<Container, LispError> {
    let result = param
        .iter()
        .fold(Ok(number(0)), |mut acc, item| match *item.borrow() {
            DataObject::Number(_) | DataObject::Float(_) => {
                plus(&mut acc.as_mut().unwrap(), &item)?;
                acc
            }
            DataObject::Cons(_) => {
                let val = eval_s_exp(env, &item)?;
                plus(&mut acc.as_mut().unwrap(), &val)?;
                acc
            }
            DataObject::Symbol(_) => {
                let val = eval_s_exp(env, &item)?;
                plus(&mut acc.as_mut().unwrap(), &val)?;
                acc
            }
            _ => Err(LispError::expected_type(DataObject::variant_name_number())),
        });
    return result;
}

fn global_op_comparisons(
    env: &Environment,
    _symbol: &str,
    param: Container,
    op: fn(&Container, &Container) -> Result<bool, LispError>,
) -> Result<Container, LispError> {
    let mut iter = param.iter();
    let mut a = iter.next().ok_or_else(|| LispError::expected_parameter())?;
    a = eval_s_exp(env, &a)?;
    let mut b = iter.next().ok_or_else(|| LispError::expected_parameter())?;
    b = eval_s_exp(env, &b)?;
    let mut result = true;
    loop {
        // result = result && less(&a, &b)?;
        result = result && op(&a, &b)?;
        a = b;
        if !result {
            break;
        }
        b = match iter.next() {
            Some(next) => next,
            None => {
                break;
            }
        };

        b = eval_s_exp(env, &b)?;
    }

    Ok(if result { number(1) } else { nil() })
}

fn lt(a: &Container, b: &Container) -> Result<bool, LispError> {
    match *a.borrow() {
        DataObject::Number(anr) => match *b.borrow() {
            DataObject::Number(bnr) => Ok(anr < bnr),
            DataObject::Float(bnr) => Ok((anr as f64) < bnr),
            _ => Err(LispError::expected_type(DataObject::variant_name_number())),
        },
        DataObject::Float(anr) => match *b.borrow() {
            DataObject::Number(bnr) => Ok(anr < (bnr as f64)),
            DataObject::Float(bnr) => Ok(anr < bnr),
            _ => Err(LispError::expected_type(DataObject::variant_name_float())),
        },
        _ => Err(LispError::expected_type(DataObject::variant_name_number())),
    }
}

fn gt(a: &Container, b: &Container) -> Result<bool, LispError> {
    match *a.borrow() {
        DataObject::Number(anr) => match *b.borrow() {
            DataObject::Number(bnr) => Ok(anr > bnr),
            DataObject::Float(bnr) => Ok((anr as f64) > bnr),
            _ => Err(LispError::expected_type(DataObject::variant_name_number())),
        },
        DataObject::Float(anr) => match *b.borrow() {
            DataObject::Number(bnr) => Ok(anr > (bnr as f64)),
            DataObject::Float(bnr) => Ok(anr > bnr),
            _ => Err(LispError::expected_type(DataObject::variant_name_float())),
        },
        _ => Err(LispError::expected_type(DataObject::variant_name_number())),
    }
}

fn global_op_defvar(
    env: &Environment,
    _symbol: &str,
    param: Container,
) -> Result<Container, LispError> {
    let car = param.car();
    let a = car.borrow();
    let name = match std::ops::Deref::deref(&a) {
        DataObject::Symbol(sym) => sym.clone(),
        _ => return Err(LispError::expected_type(DataObject::variant_name_symbol())),
    };

    let init_val = eval_s_exp(env, &param.cdr().car())?;

    env.insert_binding(name, init_val.clone());

    return Ok(init_val);
}

fn global_op_defun(
    env: &Environment,
    _symbol: &str,
    param: Container,
) -> Result<Container, LispError> {
    // (defun fun-name (param list) "Optional Doc String" (body-expression))

    let (car, param) = param.shift();
    let a = car.borrow();
    let name = match std::ops::Deref::deref(&a) {
        DataObject::Symbol(sym) => sym.clone(),
        _ => return Err(LispError::expected_type(DataObject::variant_name_symbol())),
    };

    let (car, mut param) = param.shift();

    let args = car.clone();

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

    let runner = move |env: &Environment, _symbol: &str, param_values: Container| {
        let fun_env = Environment::new(Some(env.clone()));

        args.clone()
            .iter()
            .zip(param_values.iter())
            .for_each(|(n, v)| {
                let a = n.borrow();
                match std::ops::Deref::deref(&a) {
                    DataObject::Symbol(n) => fun_env.insert_binding(n.clone(), v),
                    _ => todo!(),
                }
            });

        let result = eval_s_exp(&fun_env, &body)?;
        let clone = result.clone();
        let a = result.borrow();
        let result: Result<Container, LispError> = match std::ops::Deref::deref(&a) {
            DataObject::ReturnFrom(sym, value) => {
                if sym == _symbol {
                    Ok(value.clone())
                } else {
                    Ok(clone)
                }
            }
            _ => Ok(clone),
        };
        result
    };

    env.insert_function(name, Rc::new(runner));

    return Ok(nil());
}

fn global_op_return_from(
    env: &Environment,
    _symbol: &str,
    param: Container,
) -> Result<Container, LispError> {
    let (car, param) = param.shift();
    let a = car.borrow();
    let name = match std::ops::Deref::deref(&a) {
        DataObject::Symbol(sym) => sym,
        _ => return Err(LispError::expected_type(DataObject::variant_name_symbol())),
    };

    let value = eval_s_exp(&env, &param.car())?;

    Ok(return_from(name.clone(), value))
}

fn global_op_let(
    env: &Environment,
    _symbol: &str,
    param: Container,
) -> Result<Container, LispError> {
    // (let ((var1 value1)
    //       (var2 value2)
    //       ...
    //       (varm valuem))
    //   body1
    //   body2
    //   ...
    //   bodyn)
    let new_env = Environment::new(Some(env.clone()));

    let (car, param) = param.shift();
    let mut bindings_iter = car.iter();
    while let Some(assignment) = bindings_iter.next() {
        let mut assignment_iter = assignment.iter();
        let name = assignment_iter
            .next()
            .ok_or(LispError::expected_type(DataObject::variant_name_symbol()))?;
        let a = name.borrow();
        let name = match std::ops::Deref::deref(&a) {
            DataObject::Symbol(sym) => sym,
            _ => return Err(LispError::expected_type(DataObject::variant_name_symbol())),
        };
        let value = assignment_iter
            .next()
            .ok_or(LispError::expected_expression())?;
        new_env.insert_binding(name.clone(), value);
    }

    eval_progn_body(&new_env, &param)
}

fn global_op_progn(
    env: &Environment,
    _symbol: &str,
    param: Container,
) -> Result<Container, LispError> {
    // (progn
    //   body1
    //   body2
    //   ...
    //   bodyn)

    eval_progn_body(env, &param)
}

fn global_op_if(
    env: &Environment,
    _symbol: &str,
    param: Container,
) -> Result<Container, LispError> {
    // (if test then [else])

    let (test, param) = param.shift();
    let (then, param) = param.shift();
    // let (els, _) = param.shift();

    let test_result = eval_s_exp(&env, &test)?;

    if !test_result.is_nil() {
        eval_s_exp(env, &then)
    } else {
        if param.is_cons() {
            let (els, _) = param.shift();
            eval_s_exp(env, &els)
        } else {
            Ok(nil())
        }
    }
}

fn global_op_loop(
    env: &Environment,
    _symbol: &str,
    param: Container,
) -> Result<Container, LispError> {
    // (if test then [else])

    enum Break {
        No,
        Own(Container),
        Outer,
    }

    loop {
        let result = eval_progn_body(env, &param)?;
        let shall_break = {
            let a = result.borrow();
            match std::ops::Deref::deref(&a) {
                DataObject::ReturnFrom(name, value) => {
                    if name == _symbol {
                        Break::Own(value.clone())
                    } else {
                        Break::Outer
                    }
                }
                _ => Break::No,
            }
        };
        match shall_break {
            Break::Own(container) => break Ok(eval_s_exp(env, &container)?),
            Break::Outer => break Ok(result),
            _ => {}
        }
    }
}

fn plus(acc: &mut Container, other: &Container) -> Result<(), LispError> {
    let mut a = acc.borrow_mut();
    match std::ops::DerefMut::deref_mut(&mut a) {
        DataObject::Number(acc_nr) => match *other.borrow() {
            DataObject::Number(other_nr) => {
                *acc_nr = *acc_nr + other_nr;
                Ok(())
            }
            DataObject::Float(other_nr) => {
                *a = DataObject::Float((*acc_nr as f64) + other_nr);
                Ok(())
            }
            _ => Err(LispError::expected_type(DataObject::variant_name_number())),
        },
        DataObject::Float(acc_nr) => match *other.borrow() {
            DataObject::Number(other_nr) => {
                *acc_nr += other_nr as f64;
                Ok(())
            }
            DataObject::Float(other_nr) => {
                *acc_nr += other_nr;
                Ok(())
            }
            _ => Err(LispError::expected_type(DataObject::variant_name_number())),
        },
        _ => Err(LispError::expected_type(DataObject::variant_name_number())),
    }
}

impl AstVisitor for LispInterpreter {
    type Error = LispError;
    fn visit_number(&mut self, nr: i64) -> Result<(), Self::Error> {
        self.result = Some(number(nr));
        Ok(())
    }

    fn visit_float(&mut self, nr: f64) -> Result<(), Self::Error> {
        self.result = Some(float(nr));
        Ok(())
    }

    fn visit_text(&mut self, txt: &str) -> Result<(), Self::Error> {
        self.result = Some(text(txt.to_string()));
        Ok(())
    }

    fn visit_symbol(&mut self, sym: &str) -> Result<(), Self::Error> {
        let binding = self.environment.get_binding(sym);
        match binding {
            Some(b) => {
                self.result = Some(b);
                Ok(())
            }
            None => Err(LispError::binding_not_found(sym.to_string())),
        }
    }

    fn visit_cons(&mut self, cons: &ast::Cons) -> Result<(), Self::Error> {
        let car = cons.car();
        let a = car.borrow();
        match std::ops::Deref::deref(&a) {
            ast::DataObject::Symbol(sym) => {
                let fun = self.environment.get_function(sym);
                match fun {
                    Ok(f) => f(&mut self.environment, sym, cons.cdr()),
                    Err(_) => Err(LispError::function_not_found(sym.to_string())),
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
    }

    fn visit_nil(&mut self) -> Result<(), Self::Error> {
        self.result = Some(nil());
        Ok(())
    }

    fn visit_return_from(&mut self, _sym: &str, _value: &Container) -> Result<(), Self::Error> {
        todo!()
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
    fn test_less() {
        let mut dut = LispInterpreter::new(Environment::new_root());
        let ast = cons(
            symbol("<".to_string()),
            cons(number(1), cons(number(2), nil())),
        );

        ast.visit(&mut dut).unwrap();
        assert!(dut.result.is_some());
        let result = dut.result.as_ref().unwrap();
        assert!(!result.is_nil());

        // Test with false condition
        let ast = cons(
            symbol("<".to_string()),
            cons(number(2), cons(number(1), nil())),
        );

        ast.visit(&mut dut).unwrap();
        assert!(dut.result.is_some());
        let result = dut.result.unwrap();
        assert!(result.is_nil());
    }

    #[test]
    fn test_less_number_float() {
        let mut dut = LispInterpreter::new(Environment::new_root());
        let ast = cons(
            symbol("<".to_string()),
            cons(number(1), cons(float(2.0), nil())),
        );

        ast.visit(&mut dut).unwrap();
        assert!(dut.result.is_some());
        let result = dut.result.as_ref().unwrap();
        assert!(!result.is_nil());

        // Test with false condition
        let ast = cons(
            symbol("<".to_string()),
            cons(float(2.0), cons(number(1), nil())),
        );

        ast.visit(&mut dut).unwrap();
        assert!(dut.result.is_some());
        let result = dut.result.unwrap();
        assert!(result.is_nil());
    }

    #[test]
    fn test_greater() {
        let mut dut = LispInterpreter::new(Environment::new_root());
        let ast = cons(
            symbol(">".to_string()),
            cons(number(2), cons(number(1), nil())),
        );

        ast.visit(&mut dut).unwrap();
        assert!(dut.result.is_some());
        let result = dut.result.as_ref().unwrap();
        assert!(!result.is_nil());

        // Test with false condition
        let ast = cons(
            symbol(">".to_string()),
            cons(number(1), cons(number(2), nil())),
        );

        ast.visit(&mut dut).unwrap();
        assert!(dut.result.is_some());
        let result = dut.result.unwrap();
        assert!(result.is_nil());
    }

    #[test]
    fn test_greater_number_float() {
        let mut dut = LispInterpreter::new(Environment::new_root());
        let ast = cons(
            symbol(">".to_string()),
            cons(float(2.0), cons(number(1), nil())),
        );

        ast.visit(&mut dut).unwrap();
        assert!(dut.result.is_some());
        let result = dut.result.as_ref().unwrap();
        assert!(!result.is_nil());

        // Test with false condition
        let ast = cons(
            symbol(">".to_string()),
            cons(number(1), cons(float(2.0), nil())),
        );

        ast.visit(&mut dut).unwrap();
        assert!(dut.result.is_some());
        let result = dut.result.unwrap();
        assert!(result.is_nil());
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
    fn test_return_from() {
        let mut dut = LispInterpreter::new(Environment::new_root());
        let ast = cons(
            symbol("defun".to_string()),
            cons(
                symbol("test-fun".to_string()),
                cons(
                    nil(),
                    cons(
                        cons(
                            symbol("return-from".to_string()),
                            cons(symbol("test-fun".to_string()), cons(number(42), nil())),
                        ),
                        nil(),
                    ),
                ),
            ),
        );

        ast.visit(&mut dut).unwrap();

        // Verify the function was defined
        let env = dut.environment;
        let fun = env.get_function("test-fun");
        assert!(fun.is_ok());

        // Test the defined function
        let test_ast = cons(symbol("test-fun".to_string()), nil());
        let result = eval_s_exp(&env, &test_ast).unwrap();
        assert!(matches!(*result.borrow(), DataObject::Number(42)));
    }

    #[test]
    fn test_progn() {
        let mut dut = LispInterpreter::new(Environment::new_root());
        let ast = cons(
            symbol("progn".to_string()),
            cons(
                cons(
                    symbol("defvar".to_string()),
                    cons(symbol("x".to_string()), cons(number(1), nil())),
                ),
                cons(
                    cons(
                        symbol("defvar".to_string()),
                        cons(symbol("y".to_string()), cons(number(2), nil())),
                    ),
                    cons(
                        cons(
                            symbol("+".to_string()),
                            cons(
                                symbol("x".to_string()),
                                cons(symbol("y".to_string()), nil()),
                            ),
                        ),
                        nil(),
                    ),
                ),
            ),
        );

        ast.visit(&mut dut).unwrap();
        assert!(dut.result.is_some());
        let result = dut.result.unwrap();
        assert!(matches!(*result.borrow(), DataObject::Number(3)));

        // Verify the bindings were created
        let env = dut.environment;
        let x_binding = env.get_binding("x");
        assert!(x_binding.is_some());
        let x_val = x_binding.unwrap();
        assert!(matches!(*x_val.borrow(), DataObject::Number(1)));

        let y_binding = env.get_binding("y");
        assert!(y_binding.is_some());
        let y_val = y_binding.unwrap();
        assert!(matches!(*y_val.borrow(), DataObject::Number(2)));
    }

    #[test]
    fn test_if() {
        let mut dut = LispInterpreter::new(Environment::new_root());
        let ast = cons(
            symbol("if".to_string()),
            cons(
                symbol("t".to_string()),
                cons(number(1), cons(number(2), nil())),
            ),
        );

        ast.visit(&mut dut).unwrap();
        assert!(dut.result.is_some());
        let result = dut.result.as_ref().unwrap();
        assert!(matches!(*result.borrow(), DataObject::Number(1)));

        // Test with false condition
        let ast = cons(
            symbol("if".to_string()),
            cons(nil(), cons(number(1), cons(number(2), nil()))),
        );

        ast.visit(&mut dut).unwrap();
        assert!(dut.result.is_some());
        let result = dut.result.unwrap();
        assert!(matches!(*result.borrow(), DataObject::Number(2)));
    }

    #[test]
    fn test_loop() {
        let mut dut = LispInterpreter::new(Environment::new_root());
        let ast = cons(
            symbol("defun".to_string()),
            cons(
                symbol("count".to_string()),
                cons(
                    nil(),
                    cons(
                        cons(
                            symbol("let".to_string()),
                            cons(
                                cons(cons(symbol("i".to_string()), cons(number(0), nil())), nil()),
                                cons(
                                    cons(
                                        symbol("loop".to_string()),
                                        cons(
                                            cons(
                                                symbol("if".to_string()),
                                                cons(
                                                    cons(
                                                        symbol(">".to_string()),
                                                        cons(
                                                            symbol("i".to_string()),
                                                            cons(number(1), nil()),
                                                        ),
                                                    ),
                                                    cons(
                                                        cons(
                                                            symbol("return-from".to_string()),
                                                            cons(
                                                                symbol("count".to_string()),
                                                                cons(
                                                                    symbol("i".to_string()),
                                                                    nil(),
                                                                ),
                                                            ),
                                                        ),
                                                        nil(),
                                                    ),
                                                ),
                                            ),
                                            cons(
                                                cons(
                                                    symbol("defvar".to_string()),
                                                    cons(
                                                        symbol("i".to_string()),
                                                        cons(
                                                            cons(
                                                                symbol("+".to_string()),
                                                                cons(
                                                                    symbol("i".to_string()),
                                                                    cons(number(1), nil()),
                                                                ),
                                                            ),
                                                            nil(),
                                                        ),
                                                    ),
                                                ),
                                                nil(),
                                            ),
                                        ),
                                    ),
                                    nil(),
                                ),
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
        let fun = env.get_function("count");
        assert!(fun.is_ok());

        // Test the defined function
        let test_ast = cons(symbol("count".to_string()), nil());
        let result = eval_s_exp(&env, &test_ast).unwrap();
        assert!(matches!(*result.borrow(), DataObject::Number(2)));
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
    fn test_plus_number_float() {
        let mut a = number(10);
        let b = float(20.5);
        let result = plus(&mut a, &b);
        assert!(result.is_ok());
        assert_eq!(a, float(30.5));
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
