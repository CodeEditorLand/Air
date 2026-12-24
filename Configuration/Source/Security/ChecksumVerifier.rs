//! # LibraryAir::Security::ChecksumVerifier: verify a file against its digest
//!
//! ## Contract
//!
//! - `New() -> Self`: creates a stateless verifier.
//! - `CalculateSha256(<Path>) -> Result<String>`: reads the file and returns
//!   its lowercase SHA-256 hex digest; a read error becomes
//!   `AirError::FileSystem` (mechanism: `Result`).
//! - `CalculateSha256Bytes(<Bytes>) -> String`: lowercase SHA-256 hex digest of
//!   a byte slice.
//! - `VerifySha256(<Path>, <Expected>) -> Result<bool>`: compares the computed
//!   hex digest with `Expected` using `subtle::ConstantTimeEq`.
//! - `CalculateMd5(<Path>) -> Result<String>`: legacy MD5 hex digest; a read
//!   error becomes `AirError::FileSystem` (mechanism: `Result`).
//! - `ConstantTimeCompare(<A>, <B>) -> bool`: compares two strings with
//!   `ConstantTimeEq`, returning `false` on a length mismatch.
//!
//! ## Limits
//!
//! - Constant-time comparison covers equal-length content only; both
//!   `VerifySha256` and `ConstantTimeCompare` return `false` immediately when
//!   lengths differ, so length is not hidden.
//! - `CalculateMd5` is legacy and not collision-resistant.
//! - The verifier does not stream files; each call reads the whole file into
//!   memory.

use std::path::Path;

use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

use crate::AirError;
use crate::Result;

#[path = "ChecksumVerifier/New.rs"]
pub mod New;

#[path = "ChecksumVerifier/Calculate.rs"]
pub mod Calculate;

/// Checksum verification for file integrity.
pub struct Struct;
