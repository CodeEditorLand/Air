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
//! - `DNSPort() -> u16`: `Mist::Port()` with the `MistDNS` feature, otherwise
//!   `0` (the Mist dependency is not compiled).
//! - `MUST NOT` attach the Mist resolver unless the `MistDNS` feature is
//!   compiled and `Mist::Enabled()` holds (mechanism: `cfg` + `Enabled`).
//!
//! ## Limits
//!
//! - Does not check that the DNS server is running, nor that a response
//!   resolves to `127.x.x.x`; the resolver owns that.
//! - `SecuredClientBuilder` never fails today; its `Result` stays for the build
//!   step and for the error mapping in `SecuredClient`.

use std::{sync::Arc, time::Duration};

use anyhow::Result;

/// Returns the Mist DNS port (`Mist::Port()`) with the `MistDNS` feature,
/// otherwise `0`.
pub fn DNSPort() -> u16 {

	#[cfg(feature = "MistDNS")]
	{
		return Mist::Port();
	}

	#[cfg(not(feature = "MistDNS"))]
	{
		0
	}
}

/// Create a secured `reqwest::ClientBuilder` whose resolver is the local
/// Hickory DNS server on `dns_port` (from `DNSPort()`).
///
/// The resolver is already set, so callers can add timeouts or other options
/// before calling `.build()`.
///
/// # Errors
///
/// Never returns `Err` today; the `Result` is kept for the build step.
///
/// # Examples
///
/// ```rust,no_run
/// use std::time::Duration;
///
/// use LibraryAir::HTTP::{DNSPort, SecuredClientBuilder};
///
/// #[tokio::main]
/// async fn main() -> anyhow::Result<()> {
/// 	let dns_port = DNSPort();
/// 	let client = SecuredClientBuilder(dns_port)?
/// 		.timeout(Duration::from_secs(30))
/// 		.build()?;
///
/// 	// All HTTP requests will use the local DNS server
/// 	Ok(())
/// }
/// ```
pub fn SecuredClientBuilder(dns_port:u16) -> Result<reqwest::ClientBuilder> {

	#[cfg(feature = "MistDNS")]
	{
		if Mist::Enabled() {
			let resolver =
				Arc::new(Mist::Resolver::Loopback::Struct::New(dns_port));

			return Ok(reqwest::Client::builder().dns_resolver(resolver));
		}
	}

	let _ = dns_port;

	Ok(reqwest::Client::builder())
}

/// Create a secured `reqwest::Client` whose resolver is the local DNS server
/// on `dns_port`, so `*.editor.land` queries go through the local Hickory
/// server instead of system DNS.
///
/// # Errors
///
/// Returns an error when `reqwest::ClientBuilder::build` fails, wrapped as
/// `Failed to build reqwest client: ...`.
///
/// # Examples
///
/// ```rust,no_run
/// use LibraryAir::HTTP::{DNSPort, SecuredClient};
///
/// #[tokio::main]
/// async fn main() -> anyhow::Result<()> {
/// 	let dns_port = DNSPort();
/// 	let client = SecuredClient(dns_port)?;
///
/// 	// All HTTP requests will use the local DNS server
/// 	let response = client.get("https://code.editor.land").send().await?;
/// 	Ok(())
/// }
/// ```
pub fn SecuredClient(dns_port:u16) -> Result<reqwest::Client> {

	SecuredClientBuilder(dns_port)?
		.build()
		.map_err(|e| anyhow::anyhow!("Failed to build reqwest client: {}", e))
}

/// Create a secured `reqwest::Client` with a default request timeout and the
/// local DNS resolver on `dns_port`.
///
/// # Errors
///
/// Returns an error when `reqwest::ClientBuilder::build` fails, wrapped as
/// `Failed to build reqwest client: ...`.
///
/// # Examples
///
/// ```rust,no_run
/// use std::time::Duration;
///
/// use LibraryAir::HTTP::{DNSPort, SecuredClientWithTimeout};
///
/// #[tokio::main]
/// async fn main() -> anyhow::Result<()> {
/// 	let dns_port = DNSPort();
/// 	let client =
/// 		SecuredClientWithTimeout(dns_port, Duration::from_secs(30))?;
///
/// 	// All HTTP requests will use the local DNS server with 30s timeout
/// 	Ok(())
/// }
/// ```
pub fn SecuredClientWithTimeout(
	dns_port:u16,

	timeout:Duration,
) -> Result<reqwest::Client> {

	SecuredClientBuilder(dns_port)?
		.timeout(timeout)
		.build()
		.map_err(|e| anyhow::anyhow!("Failed to build reqwest client: {}", e))
}

/// Client construction succeeds with the local resolver configured, without
/// a DNS server running.
#[cfg(test)]
mod Test {
	use super::*;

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
}
