use std::{
    cell::RefCell,
    collections::HashMap,
    ops::{AddAssign, ControlFlow, DivAssign, MulAssign, SubAssign},
    rc::Rc,
};

use crate::ast::{
    self, AstVisitor, Cons, Container, DataObject, float, nil, number, return_from, symbol, text,
};

type SpecialFormFn = Rc<dyn Fn(&Environment, &str, Container) -> Result<Container, LispError>>;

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
    functions: HashMap<String, SpecialFormFn>,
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
            Rc::new(|env, _namen, args| global_op_math(env, args, add_assign)),
        );
        ret.insert_function(
            "-".to_string(),
            Rc::new(|env, _namen, args| global_op_math(env, args, sub_assign)),
        );
        ret.insert_function(
            "*".to_string(),
            Rc::new(|env, _namen, args| global_op_math(env, args, mul_assign)),
        );
        ret.insert_function(
            "/".to_string(),
            Rc::new(|env, _namen, args| global_op_math(env, args, div_assign)),
        );
        ret.insert_function(
            "<".to_string(),
            Rc::new(|env, symbol, args| global_op_comparisons(env, symbol, args, lt)),
        );
        ret.insert_function(
            "<=".to_string(),
            Rc::new(|env, symbol, args| global_op_comparisons(env, symbol, args, lte)),
        );
        ret.insert_function(
            ">".to_string(),
            Rc::new(|env, symbol, args| global_op_comparisons(env, symbol, args, gt)),
        );
        ret.insert_function(
            ">=".to_string(),
            Rc::new(|env, symbol, args| global_op_comparisons(env, symbol, args, gte)),
        );
        ret.insert_function("and".to_string(), Rc::new(global_op_and));
        ret.insert_function("cons".to_string(), Rc::new(global_op_cons));
        ret.insert_function("car".to_string(), Rc::new(global_op_car));
        ret.insert_function("cdr".to_string(), Rc::new(global_op_cdr));
        ret.insert_function("defvar".to_string(), Rc::new(global_op_defvar));
        ret.insert_function("setf".to_string(), Rc::new(global_op_defvar)); // Is this a hack??
        ret.insert_function("defun".to_string(), Rc::new(global_op_defun));
        ret.insert_function("return-from".to_string(), Rc::new(global_op_return_from));
        ret.insert_function("let".to_string(), Rc::new(global_op_let));
        ret.insert_function("progn".to_string(), Rc::new(global_op_progn));
        ret.insert_function("if".to_string(), Rc::new(global_op_if));
        ret.insert_function("loop".to_string(), Rc::new(global_op_loop));
        ret.insert_function("while".to_string(), Rc::new(global_op_while));
        ret.insert_function("print".to_string(), Rc::new(global_op_print));

        ret.insert_binding("t".to_string(), symbol("t".to_string()));
        ret
    }

    pub fn get_binding(&self, name: &str) -> Option<Container> {
        let inner = self.0.borrow();
        inner.bindings.get(name).cloned().or_else(|| {
            inner
                .parent
                .as_ref()
                .and_then(|p| p.get_binding(name).clone())
        })
    }

    pub fn insert_binding(&self, name: String, value: Container) {
        self.0.borrow_mut().bindings.insert(name, value);
    }

    pub fn get_function(&self, name: &str) -> Result<SpecialFormFn, LispError> {
        let inner = self.0.borrow();
        match inner.functions.get(name) {
            Some(fun) => Ok(fun.clone()),
            None => match &inner.parent {
                Some(p) => p.get_function(name),
                None => Err(LispError::foo_bar()),
            },
        }
    }

    pub fn insert_function(&self, name: String, func: SpecialFormFn) {
        self.0.borrow_mut().functions.insert(name, func);
    }

    pub fn get_root(&self) -> Environment {
        let inner = self.0.borrow();
        match inner.parent.as_ref() {
            Some(parent) => parent.get_root(),
            None => self.clone(),
        }
    }

    pub fn set_print_output<T>(&self, writer: Rc<RefCell<T>>)
    where
        T: std::io::Write + 'static,
    {
        let runner = move |env: &Environment, symbol: &str, param: Container| {
            mk_global_op_print(writer.clone(), env, symbol, param)
        };

        self.insert_function("print".to_string(), Rc::new(runner));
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
    for expr in param.clone().iter() {
        result = Some(eval_s_exp(env, &expr)?);
        if matches!(
            *result.as_ref().unwrap().borrow(),
            DataObject::ReturnFrom(_, _)
        ) {
            break;
        }
    }
    match result {
        Some(r) => Ok(r),
        None => Ok(nil()),
    }
}

fn global_op_math(
    env: &Environment,
    param: Container,
    op: fn(&mut Container, &Container) -> Result<(), LispError>,
) -> Result<Container, LispError> {
    let mut iter = param.iter();
    let first = match iter.next() {
        Some(val) => eval_s_exp(env, &val)?,
        None => return Err(LispError::expected_parameter()),
    };
    let mut start = nil();
    start.shallow_copy_from(&first);

    let result = iter.try_fold(start, |mut acc, item| match *item.borrow() {
        DataObject::Number(_) | DataObject::Float(_) => match op(&mut acc, &item) {
            Ok(_) => ControlFlow::Continue(acc),
            Err(_) => todo!(),
        },
        DataObject::Cons(_) => {
            let val = eval_s_exp(env, &item);
            match val {
                Ok(val) => match op(&mut acc, &val) {
                    Ok(_) => ControlFlow::Continue(acc),
                    Err(e) => {
                        println!("ERR: {:?} got {:?}", e, val);
                        todo!()
                    }
                },
                Err(e) => ControlFlow::Break(Err(e)),
            }
        }
        DataObject::Symbol(_) => {
            let val = eval_s_exp(env, &item);
            match val {
                Ok(val) => match op(&mut acc, &val) {
                    Ok(_) => ControlFlow::Continue(acc),
                    Err(e) => {
                        println!("ERR: {:?} got {:?}", e, val);
                        todo!()
                    }
                },
                Err(e) => ControlFlow::Break(Err(e)),
            }
        }
        _ => ControlFlow::Break(Err(LispError::expected_type(
            DataObject::variant_name_number(),
        ))),
    });
    match result {
        ControlFlow::Continue(v) => Ok(v),
        ControlFlow::Break(v) => v,
    }
}

fn global_op_comparisons(
    env: &Environment,
    _symbol: &str,
    param: Container,
    op: fn(&Container, &Container) -> Result<bool, LispError>,
) -> Result<Container, LispError> {
    let mut iter = param.iter();
    let mut a = iter.next().ok_or_else(LispError::expected_parameter)?;
    a = eval_s_exp(env, &a)?;
    let mut b = iter.next().ok_or_else(LispError::expected_parameter)?;
    b = eval_s_exp(env, &b)?;
    let mut result = true;
    loop {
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

fn comp_op(
    a: &Container,
    b: &Container,
    op_i64: fn(i64, i64) -> bool,
    op_f64: fn(f64, f64) -> bool,
) -> Result<bool, LispError> {
    match *a.borrow() {
        DataObject::Number(anr) => match *b.borrow() {
            DataObject::Number(bnr) => Ok(op_i64(anr, bnr)),
            DataObject::Float(bnr) => Ok(op_f64(anr as f64, bnr)),
            _ => Err(LispError::expected_type(DataObject::variant_name_number())),
        },
        DataObject::Float(anr) => match *b.borrow() {
            DataObject::Number(bnr) => Ok(op_f64(anr, bnr as f64)),
            DataObject::Float(bnr) => Ok(op_f64(anr, bnr)),
            _ => Err(LispError::expected_type(DataObject::variant_name_float())),
        },
        _ => Err(LispError::expected_type(DataObject::variant_name_number())),
    }
}

fn lt(a: &Container, b: &Container) -> Result<bool, LispError> {
    comp_op(a, b, |a, b| a < b, |a, b| a < b)
}

fn lte(a: &Container, b: &Container) -> Result<bool, LispError> {
    comp_op(a, b, |a, b| a <= b, |a, b| a <= b)
}

fn gt(a: &Container, b: &Container) -> Result<bool, LispError> {
    comp_op(a, b, |a, b| a > b, |a, b| a > b)
}

fn gte(a: &Container, b: &Container) -> Result<bool, LispError> {
    comp_op(a, b, |a, b| a >= b, |a, b| a >= b)
}

fn global_op_and(
    env: &Environment,
    _symbol: &str,
    param: Container,
) -> Result<Container, LispError> {
    let mut ret = number(1); // TODO: True ??!
    for item in param.iter() {
        let eval_item = eval_s_exp(env, &item)?;
        if eval_item.is_nil() {
            ret = nil();
        }
    }

    Ok(ret)
}

fn global_op_cons(
    env: &Environment,
    _symbol: &str,
    param: Container,
) -> Result<Container, LispError> {
    let ret = nil();
    let mut ptr = ret.clone();
    let mut iter = param.iter().peekable();
    let mut prev = None;
    while let Some(item) = iter.next() {
        let next = iter.peek();

        let eval_item = eval_s_exp(env, &item)?;
        match next {
            Some(_) => {
                ptr.replace(DataObject::Cons(Cons::new(eval_item, nil())));
                prev = Some(ptr.clone());
                ptr = ptr.cdr();
            }
            None => {
                if let Some(ref mut prev) = prev {
                    prev.set_cdr(eval_item);
                }
            }
        }
    }

    Ok(ret)
}

fn global_op_car(
    env: &Environment,
    _symbol: &str,
    param: Container,
) -> Result<Container, LispError> {
    let param = param.car();
    let param = eval_s_exp(env, &param)?;
    Ok(param.car())
}

fn global_op_cdr(
    env: &Environment,
    _symbol: &str,
    param: Container,
) -> Result<Container, LispError> {
    let param = param.car();

    let param = eval_s_exp(env, &param)?;
    Ok(param.cdr())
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

    Ok(init_val)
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
                    DataObject::Symbol(n) => {
                        let evaluated_val = eval_s_exp(env, &v).unwrap(); // TODO, error handling!!!
                        fun_env.insert_binding(n.clone(), evaluated_val)
                    }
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

    Ok(nil())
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

    let value = eval_s_exp(env, &param.car())?;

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
    let bindings_iter = car.iter();
    for assignment in bindings_iter {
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
        new_env.insert_binding(name.clone(), eval_s_exp(env, &value)?);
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

    let test_result = eval_s_exp(env, &test)?;

    if !test_result.is_nil() {
        eval_s_exp(env, &then)
    } else if param.is_cons() {
        let (els, _) = param.shift();
        eval_s_exp(env, &els)
    } else {
        Ok(nil())
    }
}

fn global_op_loop(
    env: &Environment,
    _symbol: &str,
    param: Container,
) -> Result<Container, LispError> {
    // (loop body1 ... bodyn)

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

fn global_op_while(
    env: &Environment,
    _symbol: &str,
    param: Container,
) -> Result<Container, LispError> {
    // (while test body1 ... bodyn)

    let (test, body) = param.shift();
    let mut ret = nil();
    loop {
        let test_result = eval_s_exp(env, &test)?;
        if test_result.is_nil() {
            break Ok(ret);
        }

        ret = eval_progn_body(env, &body)?;
        let a = ret.borrow();
        match std::ops::Deref::deref(&a) {
            DataObject::ReturnFrom(name, value) => {
                if name == "nil" {
                    break Ok(eval_s_exp(env, value)?);
                } else {
                    break Ok(value.clone());
                }
            }
            _ => {}
        }
    }
}

fn mk_global_op_print<T>(
    writer: Rc<RefCell<T>>,
    _env: &Environment,
    _symbol: &str,
    param: Container,
) -> Result<Container, LispError>
where
    T: std::io::Write,
{
    // (print ...)

    for item in param.iter() {
        let a = item.borrow();
        match std::ops::Deref::deref(&a) {
            DataObject::Number(nr) => print!("{}", nr),
            DataObject::Float(_) => todo!(),
            DataObject::Text(str) => {
                if str == "\\n" {
                    write!(writer.borrow_mut(), "\n").unwrap()
                } else {
                    write!(writer.borrow_mut(), "{}", str).unwrap()
                }
            }
            DataObject::Symbol(_) => todo!(),
            DataObject::Cons(_) => todo!(),
            DataObject::Nil => todo!(),
            DataObject::ReturnFrom(_, _) => todo!(),
        }
    }
    Ok(nil())
}

fn global_op_print(
    _env: &Environment,
    _symbol: &str,
    param: Container,
) -> Result<Container, LispError> {
    let mut stdout = std::io::stdout();
    mk_global_op_print(Rc::new(RefCell::new(&mut stdout)), _env, _symbol, param)
}

fn math_op(
    acc: &mut Container,
    other: &Container,
    op_i64: fn(&mut i64, i64),
    op_f64: fn(&mut f64, f64),
) -> Result<(), LispError> {
    let mut a = acc.borrow_mut();
    match std::ops::DerefMut::deref_mut(&mut a) {
        DataObject::Number(acc_nr) => match *other.borrow() {
            DataObject::Number(other_nr) => {
                op_i64(acc_nr, other_nr);
                Ok(())
            }
            DataObject::Float(other_nr) => {
                let mut f = *acc_nr as f64;
                op_f64(&mut f, other_nr);
                *a = DataObject::Float(f);
                Ok(())
            }
            _ => Err(LispError::expected_type(DataObject::variant_name_number())),
        },
        DataObject::Float(acc_nr) => match *other.borrow() {
            DataObject::Number(other_nr) => {
                op_f64(acc_nr, other_nr as f64);
                Ok(())
            }
            DataObject::Float(other_nr) => {
                op_f64(acc_nr, other_nr);
                Ok(())
            }
            _ => Err(LispError::expected_type(DataObject::variant_name_number())),
        },
        _ => Err(LispError::expected_type(DataObject::variant_name_number())),
    }
}

fn add_assign(acc: &mut Container, other: &Container) -> Result<(), LispError> {
    math_op(acc, other, |a, b| a.add_assign(b), |a, b| a.add_assign(b))
}

fn sub_assign(acc: &mut Container, other: &Container) -> Result<(), LispError> {
    math_op(acc, other, |a, b| a.sub_assign(b), |a, b| a.sub_assign(b))
}

fn mul_assign(acc: &mut Container, other: &Container) -> Result<(), LispError> {
    math_op(acc, other, |a, b| a.mul_assign(b), |a, b| a.mul_assign(b))
}

fn div_assign(acc: &mut Container, other: &Container) -> Result<(), LispError> {
    math_op(acc, other, |a, b| a.div_assign(b), |a, b| a.div_assign(b))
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
        assert_eq!(*result.borrow(), DataObject::Number(3))
    }

    #[test]
    fn test_car() {
        let mut dut = LispInterpreter::new(Environment::new_root());
        let ast = Container::from(vec![
            symbol("car".to_string()),
            Container::from(vec![symbol("cons".to_string()), number(1), number(2)]),
        ]);

        ast.visit(&mut dut).unwrap();
        assert!(dut.result.is_some());
        let result = dut.result.unwrap();
        assert_eq!(*result.borrow(), DataObject::Number(1));
    }

    #[test]
    fn test_car_with_sexp_param() {
        let mut dut = LispInterpreter::new(Environment::new_root());
        let ast = Container::from(vec![
            symbol("car".to_string()),
            Container::from(vec![
                symbol("cons".to_string()),
                Container::from(vec![symbol("+".to_string()), number(1), number(2)]),
                number(2),
            ]),
        ]);

        ast.visit(&mut dut).unwrap();
        assert!(dut.result.is_some());
        let result = dut.result.unwrap();
        assert_eq!(*result.borrow(), DataObject::Number(3));
    }

    #[test]
    fn test_cdr() {
        let mut dut = LispInterpreter::new(Environment::new_root());
        let ast = Container::from(vec![
            symbol("cdr".to_string()),
            Container::from(vec![symbol("cons".to_string()), number(1), number(2)]),
        ]);

        ast.visit(&mut dut).unwrap();
        assert!(dut.result.is_some());
        let result = dut.result.unwrap();
        assert_eq!(*result.borrow(), DataObject::Number(2));
    }

    #[test]
    fn test_cdr_with_sexp_param() {
        let mut dut = LispInterpreter::new(Environment::new_root());
        let ast = Container::from(vec![
            symbol("cdr".to_string()),
            Container::from(vec![
                symbol("cons".to_string()),
                number(1),
                Container::from(vec![symbol("+".to_string()), number(1), number(2)]),
            ]),
        ]);

        ast.visit(&mut dut).unwrap();
        assert!(dut.result.is_some());
        let result = dut.result.unwrap();
        assert_eq!(*result.borrow(), DataObject::Number(3));
    }

    #[test]
    fn test_comparison() {
        let mut dut = LispInterpreter::new(Environment::new_root());

        let testcases = vec![
            (">", number(2), number(1), true),
            (">", number(2), number(2), false),
            (">", number(1), number(2), false),
            (">", number(2), float(1.0), true),
            (">", float(2.0), number(1), true),
            (">", float(2.0), float(1.0), true),
            (">=", number(2), number(1), true),
            (">=", number(2), number(2), true),
            (">=", number(1), number(2), false),
            (">=", number(2), float(1.0), true),
            (">=", float(2.0), number(1), true),
            (">=", float(2.0), float(1.0), true),
            ("<", number(1), number(2), true),
            ("<", number(2), number(2), false),
            ("<", number(2), number(1), false),
            ("<", number(1), float(2.0), true),
            ("<", float(1.0), number(2), true),
            ("<", float(1.0), float(2.0), true),
            ("<=", number(1), number(2), true),
            ("<=", number(2), number(2), true),
            ("<=", number(2), number(1), false),
            ("<=", number(1), float(2.0), true),
            ("<=", float(1.0), number(2), true),
            ("<=", float(1.0), float(2.0), true),
        ];

        for case in testcases {
            let clone = case.clone();
            let ast = Container::from(vec![symbol(case.0.into()), case.1, case.2]);
            ast.visit(&mut dut).unwrap();
            assert!(
                dut.result.is_some(),
                "Evaluating {:?} resulted in an Err: {:?}",
                clone,
                dut.result
            );
            let result = dut.result.as_ref().unwrap();
            assert_eq!(
                !result.is_nil(),
                case.3,
                "Expectation failed for {:?}",
                clone
            );
        }
    }

    #[test]
    fn test_comparison_with_sexp_param() {
        let mut dut = LispInterpreter::new(Environment::new_root());
        let ast = cons(
            symbol(">".to_string()),
            cons(
                cons(
                    symbol("+".to_string()),
                    cons(number(1), cons(number(2), nil())),
                ),
                cons(number(1), nil()),
            ),
        );

        ast.visit(&mut dut).unwrap();
        assert!(dut.result.is_some());
        let result = dut.result.unwrap();
        assert!(matches!(*result.borrow(), DataObject::Number(1)));
    }

    #[test]
    fn test_math() {
        let mut dut = LispInterpreter::new(Environment::new_root());

        let testcases = vec![
            ("+", number(2), number(1), number(3)),
            ("+", float(2.0), number(1), float(3.0)),
            ("+", number(2), float(1.0), float(3.0)),
            ("+", float(2.0), float(1.0), float(3.0)),
            ("-", number(2), number(1), number(1)),
            ("-", float(2.0), number(1), float(1.0)),
            ("-", number(2), float(1.0), float(1.0)),
            ("-", float(2.0), float(1.0), float(1.0)),
            ("*", number(2), number(3), number(6)),
            ("*", float(2.0), number(3), float(6.0)),
            ("*", number(2), float(3.0), float(6.0)),
            ("*", float(2.0), float(3.0), float(6.0)),
            ("/", number(6), number(3), number(2)),
            ("/", float(6.0), number(3), float(2.0)),
            ("/", number(6), float(3.0), float(2.0)),
            ("/", float(6.0), float(3.0), float(2.0)),
        ];

        for case in testcases {
            let clone = case.clone();
            let ast = Container::from(vec![symbol(case.0.into()), case.1, case.2]);
            ast.visit(&mut dut).unwrap();
            assert!(
                dut.result.is_some(),
                "Evaluating {:?} resulted in an Err: {:?}",
                clone,
                dut.result
            );
            let result = dut.result.as_ref().unwrap();
            assert_eq!(*result, case.3, "Expectation failed for {:?}", clone);
        }
    }

    #[test]
    fn test_math_with_sexp_param() {
        let mut dut = LispInterpreter::new(Environment::new_root());
        let ast = cons(
            symbol("+".to_string()),
            cons(
                cons(
                    symbol("+".to_string()),
                    cons(number(1), cons(number(2), nil())),
                ),
                cons(number(3), nil()),
            ),
        );

        ast.visit(&mut dut).unwrap();
        assert!(dut.result.is_some());
        let result = dut.result.unwrap();
        assert!(matches!(*result.borrow(), DataObject::Number(6)));
    }

    #[test]
    fn test_cons() {
        let mut dut = LispInterpreter::new(Environment::new_root());
        let ast = Container::from(vec![
            symbol("cons".to_string()),
            number(1),
            number(2),
            number(3),
        ]);

        ast.visit(&mut dut).unwrap();
        assert!(dut.result.is_some());
        let result = dut.result.unwrap();

        let car = result.car();
        let cdr = result.cdr();

        assert_eq!(*car.borrow(), DataObject::Number(1));
        assert_eq!(*cdr.car().borrow(), DataObject::Number(2));
        assert_eq!(*cdr.cdr().borrow(), DataObject::Number(3));
    }

    #[test]
    fn test_defvar() {
        let mut dut = LispInterpreter::new(Environment::new_root());
        let ast = Container::from(vec![
            symbol("defvar".to_string()),
            symbol("x".to_string()),
            number(42),
        ]);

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
    fn test_defvar_with_sexp_value() {
        let mut dut = LispInterpreter::new(Environment::new_root());
        let ast = Container::from(vec![
            symbol("defvar".to_string()),
            symbol("x".to_string()),
            Container::from(vec![symbol("+".to_string()), number(1), number(2)]),
        ]);

        ast.visit(&mut dut).unwrap();
        assert!(dut.result.is_some());
        let result = dut.result.unwrap();
        assert!(matches!(*result.borrow(), DataObject::Number(3)));

        // Verify the binding was created
        let env = dut.environment;
        let binding = env.get_binding("x");
        assert!(binding.is_some());
        let binding_val = binding.unwrap();
        assert!(matches!(*binding_val.borrow(), DataObject::Number(3)));
    }

    #[test]
    fn test_defun() {
        let mut dut = LispInterpreter::new(Environment::new_root());
        let ast = Container::from(vec![
            symbol("defun".to_string()),
            symbol("add".to_string()),
            Container::from(vec![symbol("a".to_string()), symbol("b".to_string())]),
            Container::from(vec![
                symbol("+".to_string()),
                symbol("a".to_string()),
                symbol("b".to_string()),
            ]),
        ]);

        ast.visit(&mut dut).unwrap();

        // Verify the function was defined
        let env = dut.environment;
        let fun = env.get_function("add");
        assert!(fun.is_ok());

        // Test the defined function
        let test_ast = Container::from(vec![symbol("add".to_string()), number(1), number(2)]);
        let result = eval_s_exp(&env, &test_ast).unwrap();
        assert!(matches!(*result.borrow(), DataObject::Number(3)));
    }

    #[test]
    fn test_defun_with_sexp_param() {
        let mut dut = LispInterpreter::new(Environment::new_root());
        let ast = Container::from(vec![
            symbol("defun".to_string()),
            symbol("add".to_string()),
            Container::from(vec![symbol("a".to_string()), symbol("b".to_string())]),
            Container::from(vec![
                symbol("+".to_string()),
                symbol("a".to_string()),
                symbol("b".to_string()),
            ]),
        ]);

        ast.visit(&mut dut).unwrap();

        // Verify the function was defined
        let env = dut.environment;
        let fun = env.get_function("add");
        assert!(fun.is_ok());

        // Test the defined function with sexp parameter
        let test_ast = Container::from(vec![
            symbol("add".to_string()),
            Container::from(vec![symbol("+".to_string()), number(1), number(2)]),
            number(3),
        ]);
        let result = eval_s_exp(&env, &test_ast).unwrap();
        assert!(matches!(*result.borrow(), DataObject::Number(6)));
    }

    #[test]
    fn test_return_from() {
        let mut dut = LispInterpreter::new(Environment::new_root());
        let ast = Container::from(vec![
            symbol("defun".to_string()),
            symbol("test-fun".to_string()),
            nil(),
            Container::from(vec![
                symbol("return-from".to_string()),
                symbol("test-fun".to_string()),
                number(42),
            ]),
        ]);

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
    fn test_return_from_with_sexp_value() {
        let mut dut = LispInterpreter::new(Environment::new_root());
        let ast = Container::from(vec![
            symbol("defun".to_string()),
            symbol("test-fun".to_string()),
            nil(),
            Container::from(vec![
                symbol("return-from".to_string()),
                symbol("test-fun".to_string()),
                Container::from(vec![symbol("+".to_string()), number(1), number(41)]),
            ]),
        ]);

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
    fn test_let() {
        let mut dut = LispInterpreter::new(Environment::new_root());
        let ast = Container::from(vec![
            symbol("let".to_string()),
            Container::from(vec![
                Container::from(vec![symbol("x".to_string()), number(1)]),
                Container::from(vec![symbol("y".to_string()), number(2)]),
            ]),
            Container::from(vec![
                symbol("+".to_string()),
                symbol("x".to_string()),
                symbol("y".to_string()),
            ]),
        ]);

        ast.visit(&mut dut).unwrap();
        assert!(dut.result.is_some());
        let result = dut.result.unwrap();
        assert!(matches!(*result.borrow(), DataObject::Number(3)));

        // Verify the bindings were not created in the outer environment
        let env = dut.environment;
        let x_binding = env.get_binding("x");
        assert!(x_binding.is_none());

        let y_binding = env.get_binding("y");
        assert!(y_binding.is_none());
    }

    #[test]
    fn test_let_with_sexp_value() {
        let mut dut = LispInterpreter::new(Environment::new_root());
        let ast = Container::from(vec![
            symbol("let".to_string()),
            Container::from(vec![
                Container::from(vec![symbol("x".to_string()), number(1)]),
                Container::from(vec![
                    symbol("y".to_string()),
                    Container::from(vec![symbol("+".to_string()), number(1), number(1)]),
                ]),
            ]),
            Container::from(vec![
                symbol("+".to_string()),
                symbol("x".to_string()),
                symbol("y".to_string()),
            ]),
        ]);

        ast.visit(&mut dut).unwrap();
        assert!(dut.result.is_some());
        let result = dut.result.unwrap();
        assert!(matches!(*result.borrow(), DataObject::Number(3)));

        // Verify the bindings were not created in the outer environment
        let env = dut.environment;
        let x_binding = env.get_binding("x");
        assert!(x_binding.is_none());

        let y_binding = env.get_binding("y");
        assert!(y_binding.is_none());
    }

    #[test]
    fn test_progn() {
        let mut dut = LispInterpreter::new(Environment::new_root());
        let ast = Container::from(vec![
            symbol("progn".to_string()),
            Container::from(vec![
                symbol("defvar".to_string()),
                symbol("x".to_string()),
                number(1),
            ]),
            Container::from(vec![
                symbol("defvar".to_string()),
                symbol("y".to_string()),
                number(2),
            ]),
            Container::from(vec![
                symbol("+".to_string()),
                symbol("x".to_string()),
                symbol("y".to_string()),
            ]),
        ]);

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
        let ast = Container::from(vec![
            symbol("if".to_string()),
            symbol("t".to_string()),
            number(1),
            number(2),
        ]);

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
        let ast = Container::from(vec![
            symbol("defun".to_string()),
            symbol("count".to_string()),
            nil(),
            Container::from(vec![
                symbol("let".to_string()),
                Container::from(vec![Container::from(vec![
                    symbol("i".to_string()),
                    number(0),
                ])]),
                Container::from(vec![
                    symbol("loop".to_string()),
                    Container::from(vec![
                        symbol("if".to_string()),
                        Container::from(vec![
                            symbol(">".to_string()),
                            symbol("i".to_string()),
                            number(1),
                        ]),
                        Container::from(vec![
                            symbol("return-from".to_string()),
                            symbol("count".to_string()),
                            symbol("i".to_string()),
                        ]),
                    ]),
                    Container::from(vec![
                        symbol("defvar".to_string()),
                        symbol("i".to_string()),
                        Container::from(vec![
                            symbol("+".to_string()),
                            symbol("i".to_string()),
                            number(1),
                        ]),
                    ]),
                ]),
            ]),
        ]);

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
    fn test_while() {
        let mut dut = LispInterpreter::new(Environment::new_root());
        let ast = Container::from(vec![
            symbol("defun".to_string()),
            symbol("count".to_string()),
            nil(),
            Container::from(vec![
                symbol("let".to_string()),
                Container::from(vec![Container::from(vec![
                    symbol("i".to_string()),
                    number(0),
                ])]),
                Container::from(vec![
                    symbol("while".to_string()),
                    Container::from(vec![
                        symbol("<".to_string()),
                        symbol("i".to_string()),
                        number(2),
                    ]),
                    Container::from(vec![
                        symbol("defvar".to_string()),
                        symbol("i".to_string()),
                        Container::from(vec![
                            symbol("+".to_string()),
                            symbol("i".to_string()),
                            number(1),
                        ]),
                    ]),
                ]),
                symbol("i".to_string()),
            ]),
        ]);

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
    fn test_add() {
        let mut a = number(10);
        let b = number(20);
        let result = add_assign(&mut a, &b);
        assert!(result.is_ok());
        assert_eq!(a, number(30));
    }

    #[test]
    fn test_add_number_float() {
        let mut a = number(10);
        let b = float(20.5);
        let result = add_assign(&mut a, &b);
        assert!(result.is_ok());
        assert_eq!(a, float(30.5));
    }

    #[test]
    fn test_sub() {
        let mut a = number(10);
        let b = number(20);
        let result = sub_assign(&mut a, &b);
        assert!(result.is_ok());
        assert_eq!(a, number(-10));
    }

    #[test]
    fn test_sub_number_float() {
        let mut a = number(10);
        let b = float(20.5);
        let result = sub_assign(&mut a, &b);
        assert!(result.is_ok());
        assert_eq!(a, float(-10.5));
    }

    #[test]
    fn test_mul() {
        let mut a = number(10);
        let b = number(20);
        let result = mul_assign(&mut a, &b);
        assert!(result.is_ok());
        assert_eq!(a, number(200));
    }

    #[test]
    fn test_mul_number_float() {
        let mut a = number(10);
        let b = float(20.5);
        let result = mul_assign(&mut a, &b);
        assert!(result.is_ok());
        assert_eq!(a, float(205.0));
    }

    #[test]
    fn test_div() {
        let mut a = number(20);
        let b = number(10);
        let result = div_assign(&mut a, &b);
        assert!(result.is_ok());
        assert_eq!(a, number(2));
    }

    #[test]
    fn test_div_number_float() {
        let mut a = number(20);
        let b = float(4.0);
        let result = div_assign(&mut a, &b);
        assert!(result.is_ok());
        assert_eq!(a, float(5.0));
    }

    #[test]
    fn test_plus_err() {
        let mut a = number(10);
        let b = nil();
        let result = add_assign(&mut a, &b);
        assert!(result.is_err());
        assert_eq!(a, number(10));
    }
}
