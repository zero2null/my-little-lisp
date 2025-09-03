pub enum DataObject {
    Number(i64),
    Symbol(String),
    Cons(Cons),
    Nil,
}

pub struct Cons {
    car: Box<DataObject>,
    cdr: Box<DataObject>,
}

impl Cons {
    pub fn new(car: Box<DataObject>, cdr: Box<DataObject>) -> Cons {
        Cons { car, cdr }
    }

    pub fn car(&self) -> &Box<DataObject> {
        &self.car
    }

    pub fn cdr(&self) -> &Box<DataObject> {
        &self.cdr
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cons() {
        let cons1 = Cons::new(
            Box::new(DataObject::Number(1)),
            Box::new(DataObject::Cons(Cons::new(
                Box::new(DataObject::Number(2)),
                Box::new(DataObject::Nil),
            ))),
        );

        match cons1.car.as_ref() {
            DataObject::Number(nr) => assert_eq!(*nr, 1),
            DataObject::Symbol(_) => assert!(false),
            DataObject::Cons(_) => assert!(false),
            DataObject::Nil => assert!(false),
        }

        match cons1.cdr.as_ref() {
            DataObject::Number(_) => assert!(false),
            DataObject::Symbol(_) => assert!(false),
            DataObject::Cons(cons) => {
                match cons.car.as_ref() {
                    DataObject::Number(nr) => assert_eq!(*nr, 2),
                    DataObject::Symbol(_) => assert!(false),
                    DataObject::Cons(_) => assert!(false),
                    DataObject::Nil => assert!(false),
                };
                match cons.cdr.as_ref() {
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
