//! # LibraryAir::Security: rate limiting, credentials and audit
//!
//! ## Contract
//!
//! - `SecureBytes`, `SecurityEvent`, `SecurityEventType`, `SecuritySeverity`,
//!   `SecurityAuditor`, `RateLimitConfig`, `TokenBucket`, `RateLimiter`,
//!   `RateLimitStatus`, `ChecksumVerifier`, `SecureStorage` and `Test`: child
//!   modules of Air's security surface.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child modules own their
//!   behaviour and guarantees.
//!
//! ## Categories
//!
//! - `Audit` groups `SecurityEvent`, `SecurityEventType`, `SecuritySeverity` and
//!   `SecurityAuditor`.
//! - `RateLimit` groups `RateLimitConfig`, `TokenBucket` (`pub(crate)`),
//!   `RateLimiter` and `RateLimitStatus`.
//! - `Storage` groups `SecureBytes`, `ChecksumVerifier` and `SecureStorage`.
//! - `Tests` is the private `#[cfg(test)]` test module.
//!
//! The public categories are re-exported at this root, so every original path
//! (`Security::<Child>`) remains valid, including the crate-visible
//! `TokenBucket`.
//!
//! Schema index: this file declares its category routers and holds no
//! definition of its own.

pub mod Audit;

pub mod RateLimit;

pub mod Storage;

#[cfg(test)]
mod Tests;

pub use Audit::*;

pub use RateLimit::*;

pub use Storage::*;

pub(crate) use RateLimit::TokenBucket;
