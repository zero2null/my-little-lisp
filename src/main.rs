use std::io::Read;

use my_little_lisp::{interpreter::LispInterpreter, parser::Parser, scanner::Scanner};

fn main() {
    println!("Hello, world!");

    let stdin = std::io::stdin();
    let reader = std::io::BufReader::new(stdin);

    let scanner = Scanner::new(reader.bytes().map(|x| x.unwrap() as char));
    let parser = Parser::new(scanner);

    let mut interp = LispInterpreter::new(None);

    let cnt = parser
        .map(|x| {
            println!("AST: {:?}", x);
            x
        })
        .map(|x| {
            x.visit(&mut interp).unwrap();
            println!("{:?}", interp.result())
        })
        .count();

    println!("Processed {} elements.", cnt);
}
