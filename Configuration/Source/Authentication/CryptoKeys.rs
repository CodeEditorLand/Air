//! # Authentication::CryptoKeys: the signing and encryption keys
//!
//! ## Contract
//!
//! - `Struct { SigningKey, EncryptionKey }`: the Ed25519 signing key pair and
//!   the 32-byte AES-256-GCM encryption key.
//! - `MUST` keep signing and encryption in separate typed fields: one cannot
//!   stand in for the other (mechanism: field types).
//!
//! ## Limits
//!
//! - Holds no generation, persistence or zeroization logic; the keys are
//!   supplied and used by `AuthenticationService`.
//! - The encryption key is a plain byte array with no protected wrapper.

/// Cryptographic keys used by the authentication service.
#[derive(Debug)]
pub struct AuthenticationCryptoKeys {
	/// Ed25519 key pair used to sign session tokens.
	pub SigningKey: ring::signature::Ed25519KeyPair,

	/// 32-byte AES-256-GCM key used to encrypt and decrypt passwords.
	pub EncryptionKey: [u8; 32],
}

use ring::signature;
