use crate::{Error, Message};

pub type Result<'a, T> = std::result::Result<T, Error<Message<'a>>>;
