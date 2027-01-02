//! # LibraryAir::Binary::Address::NormalizeClientAddress: map a wildcard bind address to loopback for client connections; every other address is returned trimmed and unchanged

/// Map a wildcard bind address to loopback for client connections; every other
/// address is returned trimmed and unchanged.
pub(crate) fn Fn(Address: &str) -> String {
	let Address = Address.trim();

	if let Some(Port) = Address.strip_prefix("0.0.0.0:") {
		format!("127.0.0.1:{}", Port)
	} else if let Some(Port) = Address.strip_prefix("[::]:") {
		format!("[::1]:{}", Port)
	} else {
		Address.to_string()
	}
}

use crate::*;
