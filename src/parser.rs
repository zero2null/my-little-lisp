use std::iter::Peekable;

use crate::ast::{Cons, Container, DataObject, float, nil, number, symbol, text};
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
            let cons = nil();
            parse_cons(cons, src)
        }
        Token::RBrace => panic!("Better error handling needed :-O"),
        Token::Tick => todo!(),
        Token::Comma => todo!(),
        Token::Number(nr) => number(nr),
        Token::Float(nr) => float(nr),
        Token::Text(txt) => text(txt),
        Token::Symbol(sym) => symbol(sym),
    }
}

fn parse_cons<T>(cons: Container, src: &mut Peekable<T>) -> Container
where
    T: Iterator<Item = Token>,
{
    let mut next = src.peek();
    let ret = cons;
    let mut next_cons = ret.clone();

    loop {
        if let Some(token) = next {
            match token {
                Token::RBrace => {
                    src.next();
                    break; // return ret;
                }
                _ => {
                    next_cons.replace(DataObject::Cons(Cons::nil()));
                    let data_object = parse_data_object(src.next().unwrap(), src);
                    next_cons.borrow_mut().set_car(data_object);
                    let temp = next_cons.borrow().cdr();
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
    fn test_parse_cons() {
        let token = vec![
            Token::LBrace,
            Token::Number(1),
            Token::Number(2),
            Token::RBrace,
        ];

        let parser = Parser::new(token.into_iter());

        let c: Vec<Container> = parser.collect();

        assert_eq!(c.len(), 1);

        println!("{:?}", *c[0].cdr().cdr().borrow());

        assert!(matches!(*c[0].car().borrow(), DataObject::Number(1)));
        assert!(matches!(*c[0].cdr().car().borrow(), DataObject::Number(2)));
        assert!(matches!(*c[0].cdr().cdr().borrow(), DataObject::Nil));
    }

    #[test]
    fn test_parse() {
        let token = vec![
            Token::LBrace,
            Token::Symbol("sym".to_string()),
            Token::Text("txt".to_string()),
            Token::LBrace,
            Token::Number(1),
            Token::RBrace,
            Token::Number(1),
            Token::Number(2),
            Token::RBrace,
        ];

        let parser = Parser::new(token.into_iter());

        let c: Vec<Container> = parser.collect();

        assert_eq!(c.len(), 1);

        assert!(matches!(*c[0].car().borrow(), DataObject::Symbol(_)));

        assert!(matches!(*c[0].cdr().car().borrow(), DataObject::Text(_)));

        assert!(matches!(
            *c[0].cdr().cdr().cdr().car().borrow(),
            DataObject::Number(1)
        ));

        assert!(matches!(
            *c[0].cdr().cdr().cdr().cdr().car().borrow(),
            DataObject::Number(2)
        ));

        assert!(matches!(
            *c[0].cdr().cdr().cdr().cdr().cdr().borrow(),
            DataObject::Nil
        ));
    }
}
