use std::fs::File;
use std::io::{BufReader, Read};
use std::path::PathBuf;

use clap::command;
use my_little_lisp::{
    interpreter::{Environment, eval_s_exp},
    parser::Parser,
    scanner::Scanner,
    serializer::LispSerializer,
};

#[derive(clap::Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    input_file: Option<PathBuf>,
}

fn main() {
    let args = <Args as clap::Parser>::parse();

    let reader: Box<dyn Read> = match args.input_file {
        Some(path) => {
            let file = File::open(path).expect("Failed to open file");
            Box::new(BufReader::new(file))
        }
        None => Box::new(BufReader::new(std::io::stdin())),
    };

    let scanner = Scanner::new(reader.bytes().map(|x| x.unwrap() as char));
    let parser = Parser::new(scanner);

    let environment = Environment::new_root();

    let cnt = parser
        .inspect(|x| {
            let buf: Vec<u8> = Vec::new();
            let mut dut = LispSerializer::new(buf, true);
            x.visit(&mut dut).unwrap();
            let buf = dut.get_writer();
            let ascii = String::from_utf8_lossy(&buf);
            println!("{}", ascii);
        })
        .map(|x| {
            let result = eval_s_exp(&environment, &x);
            println!("{:?}", result)
        })
        .count();

    println!("Processed {} elements.", cnt);
}
