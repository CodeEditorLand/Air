//! # LibraryAir::HTTP: secured HTTP clients with DNS override
//!
//! ## Contract
//!
//! - `SecuredClientBuilder(<DNSPort>) -> Result<ClientBuilder>`: with the
//!   `MistDNS` feature and `MistDNS` enabled in the environment, a reqwest
//!   builder whose resolver is `Mist::Resolver::Loopback` on `<DNSPort>`;
//!   otherwise a plain reqwest builder (default resolver).
//! - `SecuredClient(<DNSPort>) -> Result<Client>`: builds that client.
//! - `SecuredClientWithTimeout(<DNSPort>, <Timeout>) -> Result<Client>`: builds
//!   it with a request timeout.
//! - `DNSPort() -> u16`: `Mist::Function::Port::Fn()` with the `MistDNS`
//!   feature, otherwise `0` (the Mist dependency is not compiled).
//! - `MUST NOT` attach the Mist resolver unless the `MistDNS` feature is
//!   compiled and `Mist::Function::Enabled::Fn()` holds (mechanism: `cfg` +
//!   `Enabled`).
//!
//! ## Limits
//!
//! - Does not check that the DNS server is running, nor that a response
//!   resolves to `127.x.x.x`; the resolver owns that.
//! - `SecuredClientBuilder` never fails today; its `Result` stays for the build
//!   step and for the error mapping in `SecuredClient`.

pub mod DNSPort;

pub mod SecuredClientBuilder;

pub mod SecuredClient;

pub mod SecuredClientWithTimeout;

/// Client construction succeeds with the local resolver configured, without
/// a DNS server running.
#[cfg(test)]
mod Test {

	/// Assert `SecuredClient` builds against a port with no DNS server.
	#[test]
	fn test_secured_client_creation() {
		// Should succeed even if DNS server isn't running (client creation
		// doesn't require DNS)
		assert!(SecuredClient(15353).is_ok(), "Client creation should succeed");
	}

	/// Assert `SecuredClientBuilder` builds against a port with no DNS
	/// server.
	#[test]
	fn test_secured_client_builder_creation() {
		assert!(
			SecuredClientBuilder(15354).is_ok(),
			"ClientBuilder creation should succeed"
		);
	}

	use super::*;
	use crate::HTTP::SecuredClient::Fn as SecuredClient;
	use crate::HTTP::SecuredClientBuilder::Fn as SecuredClientBuilder;
}

use std::{sync::Arc, time::Duration};

use anyhow::Result;
