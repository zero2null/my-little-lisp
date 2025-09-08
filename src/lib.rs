pub mod ast;
pub mod list;
pub mod parser;
pub mod scanner;
pub mod serializer;

pub enum Error {
    Io(std::io::Error),
}

impl From<std::io::Error> for Error {
    fn from(value: std::io::Error) -> Self {
        Error::Io(value)
    }
}
