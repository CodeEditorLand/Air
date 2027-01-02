//! # LibraryAir::HTTP::SecuredClientBuilder: create a secured `reqwest::ClientBuilder` whose resolver is the local Hickory DNS server on `dns_port` (from `DNSPort()`)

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
pub fn Fn(dns_port: u16) -> Result<reqwest::ClientBuilder> {
	#[cfg(feature = "MistDNS")]
	{
		if Mist::Function::Enabled::Fn() {
			let resolver = Arc::new(
				Mist::Resolver::Loopback::ResolverLoopback::New(dns_port),
			);

			return Ok(reqwest::Client::builder().dns_resolver(resolver));
		}
	}

	let _ = dns_port;

	Ok(reqwest::Client::builder())
}

use std::{sync::Arc, time::Duration};

use anyhow::Result;
