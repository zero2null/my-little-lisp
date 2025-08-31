use my_little_lisp::scanner::Scanner;

fn main() {
    println!("Hello, world!");

    let s = "()',123".to_string();
    let si = s.bytes();

    let s = Scanner::new(si.map(|b| b as char));

    for t in s {
        println!("Token {:?}", t);
    }
}
