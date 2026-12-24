use Vine::Error::VineError::Enum as VineError;

/// `Result<T, VineError>` convenience alias.
pub type Type<T> = Vine::Error::Result::Type<T>;
