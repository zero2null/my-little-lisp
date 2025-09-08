use std::io::Write;

use crate::{Error, ast::*};

pub struct LispSerializer<T>
where
    T: Write,
{
    writer: T,
}

impl<T> LispSerializer<T>
where
    T: Write,
{
    pub fn new(writer: T) -> LispSerializer<T> {
        Self { writer }
    }

    pub fn get_writer(self) -> T {
        self.writer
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
            car.borrow_mut().visit(self);

            self.writer.write_all(" ".as_bytes())?;

            let cdr = cons.cdr();
            cdr.borrow_mut().visit(self);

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
    use std::{cell::RefCell, rc::Rc};

    use super::*;

    #[test]
    fn stest_serializer() {
        let ast = DataObject::Cons(Cons::new(
            Rc::new(RefCell::new(DataObject::Number(1))),
            Rc::new(RefCell::new(DataObject::Cons(Cons::new(
                Rc::new(RefCell::new(DataObject::Number(2))),
                Rc::new(RefCell::new(DataObject::Nil)),
            )))),
        ));
        let buf: Vec<u8> = Vec::new();
        let mut dut = LispSerializer::new(buf);
        ast.visit(&mut dut);
        // println!("{:?}", dut.get_writer());
        let buf = dut.get_writer();
        let ascii = String::from_utf8_lossy(&buf);
        println!("{}", ascii);
        assert!(false);
    }
}
