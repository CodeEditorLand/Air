//! # LibraryAir::Binary::Address::DaemonReachable: whether a daemon accepts a TCP connection at `Address` within 300 ms

/// Whether a daemon accepts a TCP connection at `Address` within 300 ms.
pub(crate) async fn Fn(Address: &str) -> bool {
	match tokio::time::timeout(
		Duration::from_millis(300),
		tokio::net::TcpStream::connect(Address),
	)
	.await
	{
		Ok(Ok(_)) => true,

		_ => false,
	}
}

use crate::*;
