use std::error::Error;
use std::fmt::Display;

#[derive(Debug)]
pub struct Message(String);

impl Message {
    pub(crate) fn new(text: impl Into<String>) -> Self {
        Self(text.into())
    }
}

impl Display for Message {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Error for Message {}

#[cfg(test)]
mod tests {
    use super::*;

    #[ignore]
    #[test]
    fn test_message_new() {
        println!("{}", Message::new("This is heresy!"))
    }
}
