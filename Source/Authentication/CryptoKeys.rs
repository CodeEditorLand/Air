//! # Authentication::CryptoKeys: the signing and encryption keys
//!
//! ## What this is
//!
//! Holds the Ed25519 signing key pair and the 32-byte encryption key used by
//! the authentication service.
//!
//! ## What it refuses
//!
//! - A key used as the other kind: signing and encryption are separate fields
//!   with separate types, so one cannot stand in for the other by accident.

use ring::signature;

/// Cryptographic keys
#[derive(Debug)]
pub struct CryptoKeys {
	pub SigningKey:ring::signature::Ed25519KeyPair,

	pub EncryptionKey:[u8; 32],
}
