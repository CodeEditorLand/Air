//! # LibraryAir::Vine::Error::Result: `Result<T, VineError>` convenience alias

/// `Result<T, VineError>` convenience alias.
pub type ErrorResultType<T> = Vine::Error::Result::ErrorResultType<T>;

use Vine::Error::VineError::ErrorVineError as VineError;
