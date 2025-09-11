use crate::ast::{Cons, Container, DataObject};

pub fn nil() -> Container {
    Container::new(DataObject::Nil)
}

pub fn number(nr: i64) -> Container {
    Container::new(DataObject::Number(nr))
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
