pub mod ast;
pub mod interpreter;
pub mod list;
pub mod parser;
pub mod scanner;
pub mod serializer;

#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),
    LispRuntime(),
}

impl From<std::io::Error> for Error {
    fn from(value: std::io::Error) -> Self {
        Error::Io(value)
    }
}
