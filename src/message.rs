use std::borrow::Cow;
use std::error::Error;
use std::fmt::Display;

#[derive(Debug)]
pub struct Message<'a>(Cow<'a, str>);

impl<'a> Message<'a> {
    pub fn new(text: impl Into<Cow<'a, str>>) -> Self {
        Self(text.into())
    }
}

impl Display for Message<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Error for Message<'_> {}

#[cfg(test)]
mod tests {
    use super::*;

    #[ignore]
    #[test]
    fn test_message_new() {
        println!("{}", Message::new("This is heresy!"))
    }
}
