//! # LibraryAir::Binary::Address::ResolveBindAddress: resolve a `host:port` or `[IPv6]:port` bind address to a socket address

/// Resolve a `host:port` or `[IPv6]:port` bind address to a socket address.
pub(crate) fn Fn(Address: &str) -> Result<SocketAddr, String> {
	if let Ok(Parsed) = Address.parse::<SocketAddr>() {
		return Ok(Parsed);
	}

	let mut Addresses = Address
		.to_socket_addrs()
		.map_err(|e| format!("Invalid bind address '{}': {}", Address, e))?;

	use std::net::ToSocketAddrs;

	Addresses.next().ok_or_else(|| {
		format!("Bind address '{}' resolved to no socket address", Address)
	})
}

use crate::*;
