use crate::{Error, Message};

pub type Result<T> = std::result::Result<T, Error<Message>>;
