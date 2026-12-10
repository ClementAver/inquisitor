use crate::message::Message;
use backtrace::Backtrace;
use std::{
    borrow::Cow,
    fmt::{Debug, Display, Formatter},
};

#[derive(Debug)]
struct Error<T: std::error::Error> {
    inner: T,
    backtrace: Backtrace,
}

impl<T: std::error::Error> Display for Error<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}\n{:?}", self.inner, self.backtrace)
    }
}

impl<'a> Error<Message<'a>> {
    fn new(text: impl Into<Cow<'a, str>>) -> Self {
        Self {
            inner: Message::new(text),
            backtrace: Backtrace::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_debug() {
        println!("{:?}", Error::new("test error"));
    }

    #[test]
    fn test_error_display() {
        println!("{}", Error::new("test error"));
    }
}
