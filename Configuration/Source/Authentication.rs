//! # Air::Authentication: the authentication service
//!
//! ## What this is
//!
//! The module interface for Air's authentication service (sessions,
//! credential storage, crypto keys and the service itself); it declares
//! `AuthSession`, `CredentialsStore`, `CryptoKeys` and `AuthenticationService`
//! and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the service owns
//!   credential and crypto failures.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod AuthSession;

pub mod CredentialsStore;

pub mod CryptoKeys;

pub mod AuthenticationService;
