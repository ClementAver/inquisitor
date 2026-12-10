use std::borrow::Cow;
use std::error::Error;
use std::fmt::Display;

#[derive(Debug)]
pub(crate) struct Message<'a>(Cow<'a, str>);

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
