use std::iter::Peekable;

use crate::ast::{Cons, Container, DataObject};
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
    type Item = Container;

    fn next(&mut self) -> Option<Self::Item> {
        let next = self.src.next();
        match next {
            Some(next) => Some(parse_data_object(next, &mut self.src)),
            None => None,
        }
    }
}

pub fn parse_data_object<T>(token: Token, src: &mut Peekable<T>) -> Container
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
        Token::Number(nr) => Container::new(DataObject::Number(nr)),
        Token::Text(_) => todo!(),
        Token::Symbol(_) => todo!(),
    }
}

fn parse_cons<T>(cons: Cons, src: &mut Peekable<T>) -> Container
where
    T: Iterator<Item = Token>,
{
    let mut next = src.peek();
    let ret = Container::new(DataObject::Cons(cons));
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

        let c: Vec<Container> = parser.collect();
        println!("{:?}", c);
        // assert!(false);

        assert_eq!(c.len(), 1);
        assert!(matches!(*c[0].car().borrow(), DataObject::Cons(_)));
        assert!(matches!(
            *c[0].car().borrow().car().borrow(),
            DataObject::Number(1)
        ));

        assert!(matches!(
            *c[0].cdr().borrow().car().borrow(),
            DataObject::Number(1)
        ));

        assert!(matches!(
            *c[0].cdr().borrow().cdr().borrow().car().borrow(),
            DataObject::Number(2)
        ));

        assert!(matches!(
            *c[0].cdr().borrow().cdr().borrow().cdr().borrow(),
            DataObject::Cons(_)
        ));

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
