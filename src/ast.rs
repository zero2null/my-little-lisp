use std::{cell::RefCell, rc::Rc};

#[derive(Debug)]
pub enum DataObject {
    Number(i64),
    Text(String),
    Symbol(String),
    Cons(Cons),
    Nil,
}

impl DataObject {
    pub fn car(&self) -> Rc<RefCell<DataObject>> {
        match self {
            DataObject::Number(_) => todo!(),
            DataObject::Text(_) => todo!(),
            DataObject::Symbol(_) => todo!(),
            DataObject::Cons(cons) => cons.car(),
            DataObject::Nil => todo!(),
        }
    }

    pub fn set_car(&mut self, car: Rc<RefCell<DataObject>>) {
        match self {
            DataObject::Number(_) => todo!(),
            DataObject::Text(_) => todo!(),
            DataObject::Symbol(_) => todo!(),
            DataObject::Cons(cons) => cons.set_car(car),
            DataObject::Nil => todo!(),
        }
    }

    pub fn cdr(&self) -> Rc<RefCell<DataObject>> {
        match self {
            DataObject::Number(_) => todo!(),
            DataObject::Text(_) => todo!(),
            DataObject::Symbol(_) => todo!(),
            DataObject::Cons(cons) => cons.cdr(),
            DataObject::Nil => todo!(),
        }
    }

    pub fn set_cdr(&mut self, cdr: Rc<RefCell<DataObject>>) {
        match self {
            DataObject::Number(_) => todo!(),
            DataObject::Text(_) => todo!(),
            DataObject::Symbol(_) => todo!(),
            DataObject::Cons(cons) => cons.set_cdr(cdr),
            DataObject::Nil => todo!(),
        }
    }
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

    pub fn set_car(&mut self, car: Rc<RefCell<DataObject>>) {
        self.car = car;
    }

    pub fn cdr(&self) -> Rc<RefCell<DataObject>> {
        self.cdr.clone()
    }

    pub fn set_cdr(&mut self, cdr: Rc<RefCell<DataObject>>) {
        self.cdr = cdr;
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
