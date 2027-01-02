//! # LibraryAir::Vine::Error::AirCompat: air-flavour compatibility constructors for the canonical [`VineError`]

pub mod Transport;

pub mod Serialization;

pub mod ClientNotConnected;

pub mod Timeout;

pub mod TimeoutWith;

pub mod Authentication;

pub mod Authorization;

pub mod Internal;

/// Air-flavour compatibility constructors for the canonical [`VineError`].
///
/// Each method builds a canonical [`VineError`] value under Air's prior
/// variant name.
pub struct ErrorAirCompat;

use Vine::Error::VineError::ErrorVineError as VineError;
