//! # Air::Security: rate limiting, credentials and audit
//!
//! ## What this is
//!
//! Air's security surface: per-IP/per-client token-bucket rate limiting,
//! SHA-256 checksum verification, AES-GCM credential storage with PBKDF2 key
//! derivation, constant-time comparisons, zeroized memory, key rotation and
//! security event auditing; it declares `SecureBytes`, `SecurityEvent`,
//! `SecurityEventType`, `SecuritySeverity`, `SecurityAuditor`,
//! `RateLimitConfig`, `TokenBucket`, `RateLimiter`, `RateLimitStatus`,
//! `ChecksumVerifier` and `SecureStorage`.
//!
//! ## What it refuses
//!
//! - Abuse and unsafe secret handling: excess connections are rate-limited,
//!   failing comparisons use constant-time checks, and sensitive buffers are
//!   zeroized on drop.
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
