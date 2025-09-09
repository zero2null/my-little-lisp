use std::{
    cell::{Ref, RefCell, RefMut},
    rc::Rc,
};

use crate::Error;

#[derive(Debug)]
pub enum DataObject {
    Number(i64),
    Text(String),
    Symbol(String),
    Cons(Cons),
    Nil,
}

impl DataObject {
    pub fn car(&self) -> Container {
        match self {
            DataObject::Number(_) => todo!(),
            DataObject::Text(_) => todo!(),
            DataObject::Symbol(_) => todo!(),
            DataObject::Cons(cons) => cons.car(),
            DataObject::Nil => todo!(),
        }
    }

    pub fn set_car(&mut self, car: Container) {
        match self {
            DataObject::Number(_) => todo!(),
            DataObject::Text(_) => todo!(),
            DataObject::Symbol(_) => todo!(),
            DataObject::Cons(cons) => cons.set_car(car),
            DataObject::Nil => todo!(),
        }
    }

    pub fn cdr(&self) -> Container {
        match self {
            DataObject::Number(_) => todo!(),
            DataObject::Text(_) => todo!(),
            DataObject::Symbol(_) => todo!(),
            DataObject::Cons(cons) => cons.cdr(),
            DataObject::Nil => todo!(),
        }
    }

    pub fn set_cdr(&mut self, cdr: Container) {
        match self {
            DataObject::Number(_) => todo!(),
            DataObject::Text(_) => todo!(),
            DataObject::Symbol(_) => todo!(),
            DataObject::Cons(cons) => cons.set_cdr(cdr),
            DataObject::Nil => todo!(),
        }
    }

    pub fn visit<T>(&self, visitor: &mut T) -> Result<(), Error>
    where
        T: AstVisitor,
    {
        match self {
            DataObject::Number(nr) => visitor.visit_number(*nr),
            DataObject::Text(text) => visitor.visit_text(text),
            DataObject::Symbol(sym) => visitor.visit_symbol(sym),
            DataObject::Cons(cons) => visitor.visit_cons(cons),
            DataObject::Nil => visitor.visit_nil(),
        }
    }
}

#[derive(Debug, Clone)]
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
        self.0.borrow().car()
    }

    pub fn set_car(&mut self, car: Container) {
        self.0.borrow_mut().set_car(car);
    }

    pub fn cdr(&self) -> Container {
        self.0.borrow().cdr()
    }

    pub fn set_cdr(&mut self, cdr: Container) {
        self.0.borrow_mut().set_cdr(cdr);
    }

    pub fn visit<T>(&self, visitor: &mut T) -> Result<(), Error>
    where
        T: AstVisitor,
    {
        self.0.borrow().visit(visitor)
    }
}

#[derive(Clone, Debug)]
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
        matches!(*self.car.borrow(), DataObject::Nil)
            && matches!(*self.cdr.borrow(), DataObject::Nil)
    }
}

pub trait AstVisitor {
    // Number(i64),
    // Text(String),
    // Symbol(String),
    // Cons(Cons),
    // Nil,

    fn visit_number(&mut self, nr: i64) -> Result<(), Error>;
    fn visit_text(&mut self, text: &str) -> Result<(), Error>;
    fn visit_symbol(&mut self, sym: &str) -> Result<(), Error>;
    fn visit_cons(&mut self, cons: &Cons) -> Result<(), Error>;
    fn visit_nil(&mut self) -> Result<(), Error>;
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
}
