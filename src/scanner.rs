use std::iter::Peekable;

#[derive(Debug, PartialEq)]
pub enum Token {
    LBrace,
    RBrace,
    Tick,
    Comma,
    Number(i64),
    Float(f64),
    Text(String),
    Symbol(String),
}

pub struct Scanner<IT>
where
    IT: Iterator,
{
    src: Peekable<IT>,
}

impl<IT> Scanner<IT>
where
    IT: Iterator,
{
    pub fn new(src: IT) -> Self {
        Scanner {
            src: src.peekable(),
        }
    }
}

#[derive(Debug)]
enum ScannerError {
    Hmm,
}

fn c_to_i(c: char) -> Option<i64> {
    c.to_digit(10).map(|x| x as i64)
}

fn consume_number<IT>(iter: &mut Peekable<IT>) -> Result<Token, ScannerError>
where
    IT: Iterator<Item = char>,
{
    enum Numeric {
        Integer(i64),
        Float(f64),
    }

    let mut num: Numeric = Numeric::Integer(0);
    let mut correction: i32 = 0;
    let x = loop {
        num = match num {
            Numeric::Integer(inum) => match iter.peek() {
                Some(nr) if nr >= &'0' && nr <= &'9' => {
                    let c = *nr;
                    iter.next();
                    let num = inum * 10 + c_to_i(c).unwrap();
                    Numeric::Integer(num)
                }
                Some('.') => {
                    iter.next();
                    Numeric::Float(inum as f64)
                }
                Some(' ') | Some(')') | Some('\n') => {
                    // iter.next();
                    break num;
                }
                Some(_) => todo!(),

                None => break num,
            },
            Numeric::Float(fnum) => match iter.peek() {
                Some(nr) if nr >= &'0' && nr <= &'9' => {
                    let c = *nr;
                    iter.next();
                    let fnum = fnum * 10.0 + (c_to_i(c).unwrap() as f64);
                    correction += 1;
                    Numeric::Float(fnum)
                }
                Some('.') => {
                    todo!("Float number, already past one decimal point... need error reporting")
                }
                Some(' ') | Some(')') | Some('\n') => {
                    // iter.next();
                    break num;
                }
                Some(_) => todo!(),
                None => {
                    break num;
                }
            },
        };
    };
    let x = match x {
        Numeric::Integer(inum) => Ok(Token::Number(inum)),
        Numeric::Float(fnum) => {
            if correction > 0 {
                let divisor = 10.0_f64.powi(correction);
                Ok(Token::Float(fnum / divisor as f64))
            } else {
                todo!("Is this an error to write '2.'?")
            }
        }
    };
    x
}

fn consume_text<IT>(iter: &mut Peekable<IT>) -> Result<String, ScannerError>
where
    IT: Iterator<Item = char>,
{
    let mut txt: String = String::new();
    if iter.next() != Some('"') {
        return Err(ScannerError::Hmm);
    }
    loop {
        match iter.peek() {
            Some('"') => {
                iter.next();
                return Ok(txt);
            }
            Some(_) => {
                txt.push(iter.next().unwrap());
            }
            None => {
                return Ok(txt);
            }
        }
    }
}

fn consume_symbol<IT>(iter: &mut Peekable<IT>, mut buf: String) -> Result<String, ScannerError>
where
    IT: Iterator<Item = char>,
{
    loop {
        match iter.peek() {
            Some('"') | Some(',') | Some('(') | Some(')') | Some(' ') => {
                return Ok(buf);
            }
            Some(ch) if ch.is_ascii_graphic() => {
                buf.push(iter.next().unwrap());
            }
            Some(_) | None => {
                return Ok(buf);
            }
        }
    }
}

impl<IT> Iterator for Scanner<IT>
where
    IT: Iterator<Item = char>,
{
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let n = self.src.peek()?;
            match n {
                ' ' => {
                    self.src.next();
                    continue;
                }
                '(' => {
                    self.src.next();
                    return Some(Token::LBrace);
                }
                ')' => {
                    self.src.next();
                    return Some(Token::RBrace);
                }
                '\'' => {
                    self.src.next();
                    return Some(Token::Tick);
                }
                ',' => {
                    self.src.next();
                    return Some(Token::Comma);
                }
                nr if *nr >= '0' && *nr <= '9' => {
                    return Some(consume_number(&mut self.src).unwrap());
                }
                '-' => {
                    self.src.next();
                    match self.src.peek() {
                        Some(itm) => {
                            if *itm >= '0' && *itm <= '9' {
                                let num = consume_number(&mut self.src).unwrap();
                                match num {
                                    Token::Number(inr) => {
                                        return Some(Token::Number(-1 * inr));
                                    }
                                    Token::Float(fnr) => {
                                        return Some(Token::Float(-1.0 * fnr));
                                    }
                                    _ => todo!(),
                                }
                            } else {
                                let buf = String::from("-");
                                return Some(Token::Symbol(
                                    consume_symbol(&mut self.src, buf).unwrap(),
                                ));
                            }
                        }
                        None => todo!(),
                    }
                }
                '"' => return Some(Token::Text(consume_text(&mut self.src).unwrap())),
                ch if ch.is_ascii_graphic() => {
                    let buf = String::new();
                    return Some(Token::Symbol(consume_symbol(&mut self.src, buf).unwrap()));
                }
                _ => {
                    // Gracefully ignore the rest
                    self.src.next();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::vec;

    use super::*;

    fn do_test_scanner(input: &str, expected: Vec<Token>) {
        let si = input.bytes();

        let tkn = Scanner::new(si.map(|b| b as char));
        tkn.zip(expected)
            .map(|(act, exp)| assert_eq!(act, exp))
            .collect()
    }

    #[test]
    fn test_scanner_lbrace() {
        do_test_scanner("(", vec![Token::LBrace]);
    }

    #[test]
    fn test_scanner_rbrace() {
        do_test_scanner(")", vec![Token::RBrace]);
    }

    #[test]
    fn test_scanner_tick() {
        do_test_scanner("'", vec![Token::Tick]);
    }

    #[test]
    fn test_scanner_comma() {
        do_test_scanner(",", vec![Token::Comma]);
    }

    #[test]
    fn test_scanner_number() {
        do_test_scanner("123", vec![Token::Number(123)]);
        do_test_scanner("0", vec![Token::Number(0)]);
        do_test_scanner("-123", vec![Token::Number(-123)]);
        do_test_scanner("123 -123", vec![Token::Number(123), Token::Number(-123)]);
    }

    #[test]
    fn test_scanner_float() {
        do_test_scanner("123.456", vec![Token::Float(123.456)]);
        do_test_scanner("0.0", vec![Token::Float(0.0)]);
        do_test_scanner("-123.0", vec![Token::Float(-123.0)]);
        do_test_scanner(
            "123.0 -123.456",
            vec![Token::Float(123.0), Token::Float(-123.456)],
        );
    }

    #[test]
    fn test_scanner_string() {
        do_test_scanner("\"\"", vec![Token::Text("".to_string())]);
        do_test_scanner(
            "\"Hallo Welt\"",
            vec![Token::Text("Hallo Welt".to_string())],
        );
    }

    #[test]
    fn test_scanner_symbol() {
        do_test_scanner("Hallo", vec![Token::Symbol("Hallo".to_string())]);
        do_test_scanner("-sym", vec![Token::Symbol("-sym".to_string())]);
        do_test_scanner(
            "sym abc",
            vec![
                Token::Symbol("sym".to_string()),
                Token::Symbol("abc".to_string()),
            ],
        );
        do_test_scanner(
            "sym\nabc",
            vec![
                Token::Symbol("sym".to_string()),
                Token::Symbol("abc".to_string()),
            ],
        );
    }

    #[test]
    fn test_scanner_composition() {
        do_test_scanner(
            "Hallo(abc \"Hallo\" \ndef)\n(),'",
            vec![
                Token::Symbol("Hallo".to_string()),
                Token::LBrace,
                Token::Symbol("abc".to_string()),
                Token::Text("Hallo".to_string()),
                Token::Symbol("def".to_string()),
                Token::RBrace,
                Token::LBrace,
                Token::RBrace,
                Token::Comma,
                Token::Tick,
            ],
        );
    }
}
