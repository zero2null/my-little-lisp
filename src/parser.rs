use std::cell::RefCell;
use std::rc::Rc;

use crate::ast::{Cons, DataObject};
use crate::scanner::Token;

pub struct Parser<T>
where
    T: Iterator<Item = Token>,
{
    src: T,
}

impl<T> Parser<T>
where
    T: Iterator<Item = Token>,
{
    pub fn new(src: T) -> Parser<T> {
        Parser { src }
    }
}

impl<T> Iterator for Parser<T>
where
    T: Iterator<Item = Token>,
{
    type Item = Rc<RefCell<DataObject>>;

    fn next(&mut self) -> Option<Self::Item> {
        println!("Iterator::next()");
        let next = self.src.next();
        match next {
            Some(next) => Some(parse_data_object(next, &mut self.src)),
            None => None,
        }
    }
}

pub fn parse_data_object<T>(token: Token, src: &mut T) -> Rc<RefCell<DataObject>>
where
    T: Iterator<Item = Token>,
{
    match token {
        Token::LBrace => {
            let cons = Cons::nil();
            let cons = parse_cons(cons, src);
            Rc::new(RefCell::new(DataObject::Cons(cons)))
        }
        Token::RBrace => todo!(),
        Token::Tick => todo!(),
        Token::Comma => todo!(),
        Token::Number(_) => todo!(),
        Token::Text(_) => todo!(),
        Token::Symbol(_) => todo!(),
    }
}

fn parse_cons<T>(cons: Cons, src: &mut T) -> Cons
where
    T: Iterator<Item = Token>,
{
    let next = src.next();
    match next {
        Some(Token::LBrace) => {
            let cons = Cons::nil();
            parse_cons(cons, src)
        }
        Some(Token::RBrace) => cons,
        Some(Token::Tick) => todo!(),
        Some(Token::Comma) => todo!(),
        Some(Token::Number(nr)) => {
            let new_cons = Cons::new(
                Rc::new(RefCell::new(DataObject::Nil)), //Number(nr)
                Rc::new(RefCell::new(DataObject::Nil)),
            );
            *cons.car().borrow_mut() = DataObject::Number(nr);
            let new_cons = parse_cons(new_cons, src);
            let new_element = DataObject::Cons(new_cons);
            cons.cdr().replace(new_element);
            cons
        }
        Some(Token::Text(_)) => todo!(),
        Some(Token::Symbol(_)) => todo!(),
        None => todo!(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse() {
        let token = vec![
            Token::LBrace,
            Token::Number(1),
            Token::Number(2),
            Token::RBrace,
        ];

        let parser = Parser::new(token.into_iter());

        let c: Vec<Rc<RefCell<DataObject>>> = parser.collect();
        println!("{:?}", c);
        assert!(false);

        // [RefCell { value: Cons(Cons {
        //      car: RefCell { value: Number(1) },
        //      cdr: RefCell { value: Cons(Cons {
        //          car: RefCell { value: Number(2) },
        //          cdr: RefCell { value: Cons(Cons {
        //              car: RefCell { value: Nil },
        //              cdr: RefCell { value: Nil } })
        // } }) } }) }]
    }
}
