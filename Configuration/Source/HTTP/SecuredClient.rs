//! # LibraryAir::HTTP::SecuredClient: create a secured `reqwest::Client` whose resolver is the local DNS server on `dns_port`, so `*.editor.land` queries go through the local Hickory server instead of system DNS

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
pub fn Fn(dns_port: u16) -> Result<reqwest::Client> {
	SecuredClientBuilder(dns_port)?
		.build()
		.map_err(|e| anyhow::anyhow!("Failed to build reqwest client: {}", e))
}

use std::{sync::Arc, time::Duration};

use anyhow::Result;

use crate::HTTP::SecuredClientBuilder::Fn as SecuredClientBuilder;
