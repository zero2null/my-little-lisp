use std::io::Write;

use crate::{Error, ast::*};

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

    fn cons_visitor_inner(&mut self, cons: Container) -> Result<(), Error> {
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
    fn visit_number(&mut self, nr: i64) -> Result<(), Error> {
        self.writer
            .write_fmt(format_args!("{}", nr))
            .map_err(|e| e.into())
    }

    fn visit_text(&mut self, text: &str) -> Result<(), Error> {
        self.writer
            .write_fmt(format_args!("{}", &text))
            .map_err(|e| e.into())
    }

    fn visit_symbol(&mut self, sym: &str) -> Result<(), Error> {
        self.writer
            .write_fmt(format_args!("{}", &sym))
            .map_err(|e| e.into())
    }

    fn visit_cons(&mut self, cons: &Cons) -> Result<(), Error> {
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

    fn visit_nil(&mut self) -> Result<(), Error> {
        self.writer.write_all("()".as_bytes()).map_err(|e| e.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stest_serializer() {
        let ast = DataObject::Cons(Cons::new(
            Container::new(DataObject::Number(1)),
            Container::new(DataObject::Cons(Cons::new(
                Container::new(DataObject::Number(2)),
                Container::new(DataObject::Nil),
            ))),
        ));
        let buf: Vec<u8> = Vec::new();
        let mut dut = LispSerializer::new(buf, false);
        ast.visit(&mut dut).unwrap();
        let buf = dut.get_writer();
        let ascii = String::from_utf8_lossy(&buf);
        assert_eq!(ascii, "(1 (2 ()))")
    }

    #[test]
    fn stest_serializer_compressed() {
        let ast = DataObject::Cons(Cons::new(
            Container::new(DataObject::Number(1)),
            Container::new(DataObject::Cons(Cons::new(
                Container::new(DataObject::Cons(Cons::new(
                    Container::new(DataObject::Number(10)),
                    Container::new(DataObject::Nil),
                ))),
                Container::new(DataObject::Nil),
            ))),
        ));
        let buf: Vec<u8> = Vec::new();
        let mut dut = LispSerializer::new(buf, true);
        ast.visit(&mut dut).unwrap();
        let buf = dut.get_writer();
        let ascii = String::from_utf8_lossy(&buf);
        assert_eq!(ascii, "(1 (10))")
    }
}
