use std::io::Write;

use crate::ast::*;

#[derive(Debug)]
pub enum SerializerError {
    Io(std::io::Error),
}

impl From<std::io::Error> for SerializerError {
    fn from(value: std::io::Error) -> Self {
        SerializerError::Io(value)
    }
}

pub struct LispSerializer<T>
where
    T: Write,
{
    writer: T,
    compact: bool,
}

impl<T> LispSerializer<T>
where
    T: Write,
{
    pub fn new(writer: T, compact: bool) -> LispSerializer<T> {
        Self { writer, compact }
    }

    pub fn get_writer(self) -> T {
        self.writer
    }

    fn cons_visitor_inner(&mut self, cons: Container) -> Result<(), SerializerError> {
        match *cons.borrow() {
            DataObject::Cons(_) => {
                let car = cons.car();
                car.visit(self)?;

                if !cons.cdr().is_nil() {
                    self.writer.write_all(" ".as_bytes())?;
                    self.cons_visitor_inner(cons.cdr())
                } else {
                    Ok(())
                }
            }
            _ => cons.visit(self),
        }
    }
}

impl<T> AstVisitor for LispSerializer<T>
where
    T: Write,
{
    type Error = SerializerError;
    fn visit_number(&mut self, nr: i64) -> Result<(), Self::Error> {
        self.writer.write_fmt(format_args!("{}", nr))?;
        Ok(())
    }

    fn visit_float(&mut self, nr: f64) -> Result<(), Self::Error> {
        self.writer.write_fmt(format_args!("{}", nr))?;
        Ok(())
    }

    fn visit_text(&mut self, text: &str) -> Result<(), Self::Error> {
        self.writer.write_fmt(format_args!("\"{}\"", &text))?;
        Ok(())
    }

    fn visit_symbol(&mut self, sym: &str) -> Result<(), Self::Error> {
        self.writer.write_fmt(format_args!("{}", &sym))?;
        Ok(())
    }

    fn visit_cons(&mut self, cons: &Cons) -> Result<(), Self::Error> {
        if cons.is_nil() {
            self.writer.write_all("()".as_bytes())?;
        } else {
            self.writer.write_all("(".as_bytes())?;
            let car = cons.car();
            car.visit(self)?;

            if self.compact {
                if !cons.cdr().is_nil() {
                    self.writer.write_all(" ".as_bytes())?;
                    self.cons_visitor_inner(cons.cdr())?;
                }
            } else {
                self.writer.write_all(" ".as_bytes())?;
                let cdr = cons.cdr();
                cdr.visit(self)?;
            }

            self.writer.write_all(")".as_bytes())?;
        }
        Ok(())
    }

    fn visit_nil(&mut self) -> Result<(), Self::Error> {
        self.writer.write_all("()".as_bytes())?;
        Ok(())
    }

    fn visit_return_from(&mut self, sym: &str, value: &Container) -> Result<(), Self::Error> {
        self.writer.write_all("(return-from ".as_bytes())?;
        self.writer.write_fmt(format_args!("{}", &sym))?;
        self.writer.write_all(" ".as_bytes())?;
        value.visit(self)?;
        self.writer.write_all(")".as_bytes())?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::ast::{cons, nil, number, symbol, text};

    use super::*;

    #[test]
    fn stest_serializer() {
        let ast = cons(
            number(1),
            cons(
                number(2),
                cons(
                    text("hi".to_string()),
                    cons(symbol("sym".to_string()), nil()),
                ),
            ),
        );
        let buf: Vec<u8> = Vec::new();
        let mut dut = LispSerializer::new(buf, false);
        ast.visit(&mut dut).unwrap();
        let buf = dut.get_writer();
        let ascii = String::from_utf8_lossy(&buf);
        assert_eq!(ascii, "(1 (2 (\"hi\" (sym ()))))")
    }

    #[test]
    fn stest_serializer_compressed() {
        let ast = cons(
            number(1),
            cons(
                cons(number(10), nil()),
                cons(
                    text("hi".to_string()),
                    cons(symbol("sym".to_string()), nil()),
                ),
            ),
        );
        let buf: Vec<u8> = Vec::new();
        let mut dut = LispSerializer::new(buf, true);
        ast.visit(&mut dut).unwrap();
        let buf = dut.get_writer();
        let ascii = String::from_utf8_lossy(&buf);
        assert_eq!(ascii, "(1 (10) \"hi\" sym)")
    }

    #[test]
    fn stest_serializer_compressed_return_from() {
        let ast = return_from("my-fun".to_string(), nil());
        let buf: Vec<u8> = Vec::new();
        let mut dut = LispSerializer::new(buf, true);
        ast.visit(&mut dut).unwrap();
        let buf = dut.get_writer();
        let ascii = String::from_utf8_lossy(&buf);
        assert_eq!(ascii, "(return-from my-fun ())")
    }
}
