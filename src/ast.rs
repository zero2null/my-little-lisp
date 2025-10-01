use std::{
    cell::{Ref, RefCell, RefMut},
    rc::Rc,
};

#[derive(Debug, PartialEq)]
pub enum DataObject {
    Number(i64),
    Float(f64),
    Text(String),
    Symbol(String),
    Cons(Cons),
    Nil,
    ReturnFrom(String, Container),
}

impl DataObject {
    pub fn car(&self) -> Container {
        match self {
            DataObject::Cons(cons) => cons.car(),
            _ => todo!(),
        }
    }

    pub fn set_car(&mut self, car: Container) {
        match self {
            DataObject::Cons(cons) => cons.set_car(car),
            _ => todo!(),
        }
    }

    pub fn cdr(&self) -> Container {
        match self {
            DataObject::Cons(cons) => cons.cdr(),
            _ => todo!(),
        }
    }

    pub fn set_cdr(&mut self, cdr: Container) {
        match self {
            DataObject::Cons(cons) => cons.set_cdr(cdr),
            _ => todo!(),
        }
    }

    pub fn is_nil(&self) -> bool {
        matches!(self, DataObject::Nil)
    }

    pub fn visit<T>(&self, visitor: &mut T) -> Result<(), T::Error>
    where
        T: AstVisitor,
    {
        match self {
            DataObject::Number(nr) => visitor.visit_number(*nr),
            DataObject::Float(nr) => visitor.visit_float(*nr),
            DataObject::Text(text) => visitor.visit_text(text),
            DataObject::Symbol(sym) => visitor.visit_symbol(sym),
            DataObject::Cons(cons) => visitor.visit_cons(cons),
            DataObject::Nil => visitor.visit_nil(),
            DataObject::ReturnFrom(sym, value) => visitor.visit_return_from(sym, value),
        }
    }

    pub fn variant_name(&self) -> &'static str {
        match self {
            DataObject::Number(_) => DataObject::variant_name_number(),
            DataObject::Float(_) => DataObject::variant_name_float(),
            DataObject::Text(_) => DataObject::variant_name_text(),
            DataObject::Symbol(_) => DataObject::variant_name_symbol(),
            DataObject::Cons(_) => DataObject::variant_name_cons(),
            DataObject::Nil => DataObject::variant_name_nil(),
            DataObject::ReturnFrom(_, _) => DataObject::variant_name_return_from(),
        }
    }

    pub fn variant_name_number() -> &'static str {
        "Number"
    }

    pub fn variant_name_float() -> &'static str {
        "Float"
    }

    pub fn variant_name_text() -> &'static str {
        "Text"
    }

    pub fn variant_name_symbol() -> &'static str {
        "Symbol"
    }

    pub fn variant_name_cons() -> &'static str {
        "Cons"
    }

    pub fn variant_name_nil() -> &'static str {
        "Nil"
    }

    pub fn variant_name_return_from() -> &'static str {
        "ReturnFrom"
    }
}

pub struct ContainerIter {
    nxt: Option<Container>,
}

impl ContainerIter {
    pub fn new(container: Container) -> Self {
        ContainerIter {
            nxt: Some(container),
        }
    }
}

impl Iterator for ContainerIter {
    type Item = Container;

    fn next(&mut self) -> Option<Self::Item> {
        match self.nxt.clone() {
            Some(nxt) => {
                let a = nxt.borrow();
                match std::ops::Deref::deref(&a) {
                    DataObject::Cons(cons) => {
                        self.nxt = Some(cons.cdr());
                        Some(cons.car())
                    }
                    DataObject::Nil => {
                        self.nxt = None;
                        None
                    }
                    _ => {
                        self.nxt = None;
                        Some(nxt.clone())
                    }
                }
            }
            None => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Container(Rc<RefCell<DataObject>>);

impl Container {
    pub fn new(value: DataObject) -> Container {
        Container(Rc::new(RefCell::new(value)))
    }

    pub fn borrow(&self) -> Ref<DataObject> {
        self.0.borrow()
    }

    pub fn borrow_mut(&self) -> RefMut<DataObject> {
        self.0.borrow_mut()
    }

    pub fn replace(&self, value: DataObject) -> DataObject {
        self.0.replace(value)
    }

    pub fn car(&self) -> Container {
        self.borrow().car()
    }

    pub fn set_car(&mut self, car: Container) {
        self.borrow_mut().set_car(car);
    }

    pub fn cdr(&self) -> Container {
        self.borrow().cdr()
    }

    pub fn set_cdr(&mut self, cdr: Container) {
        self.borrow_mut().set_cdr(cdr);
    }

    pub fn visit<T>(&self, visitor: &mut T) -> Result<(), T::Error>
    where
        T: AstVisitor,
    {
        self.borrow().visit(visitor)
    }

    pub fn is_nil(&self) -> bool {
        let a = self.borrow();
        match std::ops::Deref::deref(&a) {
            DataObject::Number(_) => false,
            DataObject::Float(_) => false,
            DataObject::Text(_) => false,
            DataObject::Symbol(_) => false,
            DataObject::Cons(c) => c.is_nil(),
            DataObject::Nil => true,
            DataObject::ReturnFrom(_, _) => false,
        }
    }

    pub fn is_cons(&self) -> bool {
        let a = self.borrow();
        match std::ops::Deref::deref(&a) {
            DataObject::Number(_) => false,
            DataObject::Float(_) => false,
            DataObject::Text(_) => false,
            DataObject::Symbol(_) => false,
            DataObject::Cons(_) => true,
            DataObject::Nil => false,
            DataObject::ReturnFrom(_, _) => false,
        }
    }

    pub fn iter(self) -> ContainerIter {
        ContainerIter::new(self)
    }

    pub fn shift(&self) -> (Container, Container) {
        let car = self.car();
        let cdr = self.cdr();
        (car, cdr)
    }

    pub fn shallow_copy_from(&mut self, other: &Container) {
        let a = other.borrow();
        let dst = match std::ops::Deref::deref(&a) {
            DataObject::Number(nr) => DataObject::Number(*nr),
            DataObject::Float(nr) => DataObject::Float(*nr),
            DataObject::Text(txt) => DataObject::Text(txt.to_string()),
            DataObject::Symbol(sym) => DataObject::Symbol(sym.to_string()),
            DataObject::Cons(cons) => DataObject::Cons(cons.clone()),
            DataObject::Nil => DataObject::Nil,
            DataObject::ReturnFrom(name, value) => {
                DataObject::ReturnFrom(name.to_string(), value.clone())
            }
        };
        self.replace(dst);
    }
}

impl From<Vec<Container>> for Container {
    fn from(value: Vec<Container>) -> Self {
        let mut iter = value.into_iter().peekable();
        let head = cons(nil(), nil());
        let mut current = head.clone();
        while let Some(item) = iter.next() {
            current.set_car(item.clone());
            if iter.peek().is_some() {
                let new_cons = cons(nil(), nil());
                current.set_cdr(new_cons.clone());
                current = new_cons;
            }
        }
        head
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Cons {
    car: Container,
    cdr: Container,
}

impl Cons {
    pub fn new(car: Container, cdr: Container) -> Cons {
        Cons { car, cdr }
    }

    pub fn nil() -> Cons {
        Self::new(
            Container::new(DataObject::Nil),
            Container::new(DataObject::Nil),
        )
    }

    pub fn car(&self) -> Container {
        self.car.clone()
    }

    pub fn set_car(&mut self, car: Container) {
        self.car = car;
    }

    pub fn cdr(&self) -> Container {
        self.cdr.clone()
    }

    pub fn set_cdr(&mut self, cdr: Container) {
        self.cdr = cdr;
    }

    pub fn is_nil(&self) -> bool {
        self.car.borrow().is_nil() && self.cdr.borrow().is_nil()
    }
}

pub trait AstVisitor {
    type Error;
    fn visit_number(&mut self, nr: i64) -> Result<(), Self::Error>;
    fn visit_float(&mut self, nr: f64) -> Result<(), Self::Error>;
    fn visit_text(&mut self, text: &str) -> Result<(), Self::Error>;
    fn visit_symbol(&mut self, sym: &str) -> Result<(), Self::Error>;
    fn visit_cons(&mut self, cons: &Cons) -> Result<(), Self::Error>;
    fn visit_nil(&mut self) -> Result<(), Self::Error>;
    fn visit_return_from(&mut self, sym: &str, value: &Container) -> Result<(), Self::Error>;
}

pub fn nil() -> Container {
    Container::new(DataObject::Nil)
}

pub fn number(nr: i64) -> Container {
    Container::new(DataObject::Number(nr))
}

pub fn float(nr: f64) -> Container {
    Container::new(DataObject::Float(nr))
}

pub fn text(txt: String) -> Container {
    Container::new(DataObject::Text(txt))
}

pub fn symbol(sym: String) -> Container {
    Container::new(DataObject::Symbol(sym))
}

pub fn cons(car: Container, cdr: Container) -> Container {
    Container::new(DataObject::Cons(Cons::new(car, cdr)))
}

pub fn return_from(sym: String, value: Container) -> Container {
    Container::new(DataObject::ReturnFrom(sym, value))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cons() {
        let cons1 = Cons::new(
            Container::new(DataObject::Number(1)),
            Container::new(DataObject::Cons(Cons::new(
                Container::new(DataObject::Number(2)),
                Container::new(DataObject::Nil),
            ))),
        );

        match &*cons1.car().borrow() {
            DataObject::Number(nr) => assert_eq!(*nr, 1),
            _ => assert!(false),
        }

        match &*cons1.cdr().borrow() {
            DataObject::Cons(cons) => {
                match &*cons.car().borrow() {
                    DataObject::Number(nr) => assert_eq!(*nr, 2),
                    _ => assert!(false),
                };
                match &*cons.cdr().borrow() {
                    DataObject::Nil => assert!(true),
                    _ => assert!(false),
                }
            }
            _ => assert!(false),
        }
    }

    #[test]
    fn test_cons_is_nill() {
        let dut = Cons::new(
            Container::new(DataObject::Nil),
            Container::new(DataObject::Nil),
        );

        assert_eq!(dut.is_nil(), true)
    }

    #[test]
    fn test_container_is_nil() {
        let dut = Container::new(DataObject::Nil);
        assert!(dut.is_nil());

        let dut = Container::new(DataObject::Number(1));
        assert!(!dut.is_nil());

        let dut = Container::new(DataObject::Cons(Cons::nil()));
        assert!(dut.is_nil());
    }

    #[test]
    fn test_container_is_cons() {
        let dut = Container::new(DataObject::Number(1));
        assert!(!dut.is_cons());

        let dut = Container::new(DataObject::Text("test".to_string()));
        assert!(!dut.is_cons());

        let dut = Container::new(DataObject::Symbol("sym".to_string()));
        assert!(!dut.is_cons());

        let dut = Container::new(DataObject::Cons(Cons::new(
            Container::new(DataObject::Number(1)),
            Container::new(DataObject::Nil),
        )));
        assert!(dut.is_cons());

        let dut = Container::new(DataObject::Nil);
        assert!(!dut.is_cons());

        let dut = Container::new(DataObject::ReturnFrom(
            "sym".to_string(),
            Container::new(DataObject::Nil),
        ));
        assert!(!dut.is_cons());
    }

    #[test]
    fn test_container_iter() {
        let data = cons(number(1), cons(nil(), cons(number(3), nil())));
        let dut = ContainerIter::new(data);
        let result: Vec<Container> = dut.collect();
        let expected = vec![number(1), nil(), number(3)];
        assert_eq!(result.len(), 3);
        assert_eq!(result, expected)
    }

    #[test]
    fn test_blub() {
        let ast_vec = vec![symbol("+".into()), number(1), number(2)];
        let ast = Container::from(ast_vec);
        let expected = cons(symbol("+".into()), cons(number(1), cons(number(2), nil())));
        assert_eq!(ast, expected);
    }
}
