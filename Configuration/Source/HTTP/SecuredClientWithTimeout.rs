//! # LibraryAir::HTTP::SecuredClientWithTimeout: create a secured `reqwest::Client` with a default request timeout and the local DNS resolver on `dns_port`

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
pub fn Fn(dns_port: u16, timeout: Duration) -> Result<reqwest::Client> {
	SecuredClientBuilder(dns_port)?
		.timeout(timeout)
		.build()
		.map_err(|e| anyhow::anyhow!("Failed to build reqwest client: {}", e))
}

use std::{sync::Arc, time::Duration};

use anyhow::Result;

use crate::HTTP::SecuredClientBuilder::Fn as SecuredClientBuilder;
