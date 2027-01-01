//! # LibraryAir::Security::ChecksumVerifier: verify a file against its digest
//!
//! ## Contract
//!
//! - `New() -> Self`: creates a stateless verifier.
//! - `CalculateSHA256(<Path>) -> Result<String>`: reads the file and returns
//!   its lowercase SHA-256 hex digest; a read error becomes
//!   `AirError::FileSystem` (mechanism: `Result`).
//! - `CalculateSHA256Bytes(<Bytes>) -> String`: lowercase SHA-256 hex digest of
//!   a byte slice.
//! - `VerifySHA256(<Path>, <Expected>) -> Result<bool>`: compares the computed
//!   hex digest with `Expected` using `subtle::ConstantTimeEq`.
//! - `ConstantTimeCompare(<A>, <B>) -> bool`: compares two strings with
//!   `ConstantTimeEq`, returning `false` on a length mismatch.
//!
//! ## Limits
//!
//! - Constant-time comparison covers equal-length content only; both
//!   `VerifySHA256` and `ConstantTimeCompare` return `false` immediately when
//!   lengths differ, so length is not hidden.
//! - This security owner exposes no MD5 digest. MD5 was retired here and
//!   survives only as an optional `md5` entry in an upstream update feed's
//!   additional `UpdateInfo.checksums` map
//!   (`Updates::Manager::UpdateManager`), never as a primary or sole
//!   integrity gate.
//! - The verifier does not stream files; each call reads the whole file into
//!   memory.

#[path = "ChecksumVerifier/New.rs"]
pub mod New;

#[path = "ChecksumVerifier/Calculate.rs"]
pub mod Calculate;

/// Checksum verification for file integrity.
pub struct SecurityChecksumVerifier;

use std::path::Path;

use subtle::ConstantTimeEq;

use crate::{AirError, Result};
