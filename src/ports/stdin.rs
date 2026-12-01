use std::io;

/// Everything piped to standard input.
pub trait Stdin {
    fn read_stdin(&mut self) -> io::Result<String>;
}
