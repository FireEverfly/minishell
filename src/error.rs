use std::fmt;
use std::io;

#[derive(Debug)]
pub enum ShellError {
    IoError(io::Error),

    ParseError(String),

    ExecuteError(String),
}

impl fmt::Display for ShellError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ShellError::IoError(e) => {
                write!(f, "IO Error: {}", e)
            }

            ShellError::ParseError(e) => {
                write!(f, "Parse Error: {}", e)
            }

            ShellError::ExecuteError(e) => {
                write!(f, "Execute Error: {}", e)
            }
        }
    }
}

impl std::error::Error for ShellError {}

impl From<io::Error> for ShellError {
    fn from(error: io::Error) -> Self {
        ShellError::IoError(error)
    }
}
