use std::iter::Peekable;

#[derive(Debug, PartialEq)]
pub enum Token {
    LBrace,
    RBrace,
    Tick,
    Comma,
    Number(i64),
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
enum ScannerError {}

fn c_to_i(c: char) -> Option<i64> {
    c.to_digit(10).map(|x| x as i64)
}

fn consume_number<IT>(iter: &mut Peekable<IT>) -> Result<i64, ScannerError>
where
    IT: Iterator<Item = char>,
{
    let mut num: i64 = 0;
    loop {
        match iter.peek() {
            Some(nr) if nr >= &'0' && nr <= &'9' => {
                let c = *nr;
                iter.next();
                num = num * 10 + c_to_i(c).unwrap();
            }
            Some(' ') | Some('\n') => {
                iter.next();
                return Ok(num);
            }
            Some(_) => {
                return Ok(num);
            }
            None => {
                return Ok(num);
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
                    return Some(Token::Number(consume_number(&mut self.src).unwrap()));
                }
                '-' => {
                    self.src.next();
                    match self.src.peek() {
                        Some(itm) => {
                            if *itm >= '0' && *itm <= '9' {
                                return Some(Token::Number(
                                    -1 * consume_number(&mut self.src).unwrap(),
                                ));
                            }
                        }
                        None => todo!(),
                    }
                }
                _ => {
                    self.src.next();
                    todo!();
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
    }
}
