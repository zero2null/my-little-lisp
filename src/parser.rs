use std::cell::RefCell;
use std::iter::Peekable;
use std::rc::Rc;

use crate::ast::{Cons, DataObject};
use crate::scanner::Token;

pub struct Parser<T>
where
    T: Iterator<Item = Token>,
{
    src: Peekable<T>,
}

impl<T> Parser<T>
where
    T: Iterator<Item = Token>,
{
    pub fn new(src: T) -> Parser<T> {
        Parser {
            src: src.peekable(),
        }
    }
}

impl<T> Iterator for Parser<T>
where
    T: Iterator<Item = Token>,
{
    type Item = Rc<RefCell<DataObject>>;

    fn next(&mut self) -> Option<Self::Item> {
        let next = self.src.next();
        match next {
            Some(next) => Some(parse_data_object(next, &mut self.src)),
            None => None,
        }
    }
}

pub fn parse_data_object<T>(token: Token, src: &mut Peekable<T>) -> Rc<RefCell<DataObject>>
where
    T: Iterator<Item = Token>,
{
    match token {
        Token::LBrace => {
            let cons = Cons::nil();
            parse_cons(cons, src)
        }
        Token::RBrace => todo!(), // Error
        Token::Tick => todo!(),
        Token::Comma => todo!(),
        Token::Number(nr) => Rc::new(RefCell::new(DataObject::Number(nr))),
        Token::Text(_) => todo!(),
        Token::Symbol(_) => todo!(),
    }
}

fn parse_cons<T>(cons: Cons, src: &mut Peekable<T>) -> Rc<RefCell<DataObject>>
where
    T: Iterator<Item = Token>,
{
    let mut next = src.peek();
    let ret = Rc::new(RefCell::new(DataObject::Cons(cons)));
    let mut next_cons = ret.clone();

    loop {
        if let Some(token) = next {
            match token {
                Token::RBrace => {
                    src.next();
                    break; // return ret;
                }
                _ => {
                    let data_object = parse_data_object(src.next().unwrap(), src);
                    next_cons.borrow_mut().set_car(data_object);
                    let new_cons = Cons::nil();
                    next_cons
                        .borrow_mut()
                        .cdr()
                        .replace(DataObject::Cons(new_cons));
                    let temp = next_cons.borrow().cdr().clone();
                    next_cons = temp;
                }
            };
        } else {
            break; // return ret;
        };

        next = src.peek();
    }
    return ret;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse() {
        let token = vec![
            Token::LBrace,
            Token::LBrace,
            Token::Number(1),
            Token::RBrace,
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
        //
        //
        // Iterator::next()
        // parse_data_object: LBrace
        // parse_cons: Number
        // parse_cons: Number
        // Iterator::next()
        //
        // [RefCell { value:
        //      Cons(Cons {
        //          car: RefCell { value:
        //              Cons(Cons {
        //                  car: RefCell { value: Number(1) },
        //                  cdr: RefCell { value:
        //                      Cons(Cons {
        //                          car: RefCell { value: Nil },
        //                          cdr: RefCell { value: Nil }
        //                      })
        //                  }
        //              })
        //          },
        //          cdr: RefCell { value:
        //              Cons(Cons {
        //                  car: RefCell { value: Number(1) },
        //                  cdr: RefCell { value:
        //                      Cons(Cons {
        //                          car: RefCell { value: Number(2) },
        //                          cdr: RefCell { value:
        //                              Cons(Cons {
        //                                  car: RefCell { value: Nil },
        //                                      cdr: RefCell { value: Nil } }) } }) } }) } }) }]
    }
}
