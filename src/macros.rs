#[macro_export]
macro_rules! error {
   ($($arg:tt)*) => {
        $crate::Error::message(format!($($arg)*))
    }
}

#[macro_export]
macro_rules! bail {
   ($($arg:tt)*) => {
        Err($crate::Error::message(format!($($arg)*)))
    }
}

#[cfg(test)]
mod tests {
    use crate::{Result};

    #[test]
    fn test_message_macro() {
        let result = error!("This is heresy!");
        assert!(result.to_string().starts_with("This is heresy!"));

        let result = error!("This is {}!", "heresy");
        assert!(result.to_string().starts_with("This is heresy!"));
    }

    #[test]
    fn test_bail_macro() {
        let result: Result<()> = bail!("This is heresy!");
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .to_string()
                .starts_with("This is heresy!")
        );

        let result: Result<()> = bail!("This is {}!", "heresy");
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .to_string()
                .starts_with("This is heresy!")
        );
    }
}
