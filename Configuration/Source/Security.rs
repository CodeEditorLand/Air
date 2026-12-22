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
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod SecureBytes;

pub mod SecurityEvent;

pub mod SecurityEventType;

pub mod SecuritySeverity;

pub mod SecurityAuditor;

pub mod RateLimitConfig;

pub(crate) mod TokenBucket;

pub mod RateLimiter;

pub mod RateLimitStatus;

pub mod ChecksumVerifier;

pub mod SecureStorage;

#[cfg(test)]
mod Test;
