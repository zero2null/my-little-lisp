use std::{cell::RefCell, rc::Rc};

#[derive(Debug)]
pub enum DataObject {
    Number(i64),
    Symbol(String),
    Cons(Cons),
    Nil,
}

#[derive(Clone, Debug)]
pub struct Cons {
    car: Rc<RefCell<DataObject>>,
    cdr: Rc<RefCell<DataObject>>,
}

impl Cons {
    pub fn new(car: Rc<RefCell<DataObject>>, cdr: Rc<RefCell<DataObject>>) -> Cons {
        Cons { car, cdr }
    }

    pub fn nil() -> Cons {
        Self::new(
            Rc::new(RefCell::new(DataObject::Nil)),
            Rc::new(RefCell::new(DataObject::Nil)),
        )
    }

    pub fn car(&self) -> Rc<RefCell<DataObject>> {
        self.car.clone()
    }

    pub fn cdr(&self) -> Rc<RefCell<DataObject>> {
        self.cdr.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cons() {
        let cons1 = Cons::new(
            Rc::new(RefCell::new(DataObject::Number(1))),
            Rc::new(RefCell::new(DataObject::Cons(Cons::new(
                Rc::new(RefCell::new(DataObject::Number(2))),
                Rc::new(RefCell::new(DataObject::Nil)),
            )))),
        );

        match &*cons1.car().borrow() {
            DataObject::Number(nr) => assert_eq!(*nr, 1),
            DataObject::Symbol(_) => assert!(false),
            DataObject::Cons(_) => assert!(false),
            DataObject::Nil => assert!(false),
        }

        match &*cons1.cdr().borrow() {
            DataObject::Number(_) => assert!(false),
            DataObject::Symbol(_) => assert!(false),
            DataObject::Cons(cons) => {
                match &*cons.car().borrow() {
                    DataObject::Number(nr) => assert_eq!(*nr, 2),
                    DataObject::Symbol(_) => assert!(false),
                    DataObject::Cons(_) => assert!(false),
                    DataObject::Nil => assert!(false),
                };
                match &*cons.cdr().borrow() {
                    DataObject::Number(_) => assert!(false),
                    DataObject::Symbol(_) => assert!(false),
                    DataObject::Cons(_) => assert!(false),
                    DataObject::Nil => assert!(true),
                }
            }
            DataObject::Nil => assert!(false),
        }
    }
}
