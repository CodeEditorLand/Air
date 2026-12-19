//! # Authentication: the authentication service
//!
//! ## Contract
//!
//! - Declares `AuthSession`, `CredentialsStore`, `CryptoKeys` and
//!   `AuthenticationService`.
//! - `MUST` keep every definition in its own child file; this index owns none.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `AuthenticationService` owns
//!   credential and crypto failures.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Authenticated session and credential records.
pub mod AuthSession;

/// Credential storage.
pub mod CredentialsStore;

/// Signing and encryption keys.
pub mod CryptoKeys;

/// Authentication lifecycle service.
pub mod AuthenticationService;
