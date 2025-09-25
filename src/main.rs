use std::io::Read;

use my_little_lisp::{
    interpreter::{Environment, eval_s_exp},
    parser::Parser,
    scanner::Scanner,
};

fn main() {
    println!("Hello, world!");

    let stdin = std::io::stdin();
    let reader = std::io::BufReader::new(stdin);

    let scanner = Scanner::new(reader.bytes().map(|x| x.unwrap() as char));
    let parser = Parser::new(scanner);

    let environment = Environment::new_root();

    let cnt = parser
        .map(|x| {
            println!("AST: {:?}", x);
            x
        })
        .map(|x| {
            let result = eval_s_exp(&environment, &x);
            println!("{:?}", result)
        })
        .count();

    println!("Processed {} elements.", cnt);
}
