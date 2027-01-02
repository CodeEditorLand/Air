//! # LibraryAir::Binary::CLI::ConnectDaemonProvider: connect to the running daemon's Vine gRPC endpoint through the Air client facade, with a 5 s connection timeout

/// Connect to the running daemon's Vine gRPC endpoint through the Air
/// client facade, with a 5 s connection timeout. The address comes from
/// `ResolveDaemonAddress` so a daemon started with `--Bind` or a configured
/// `gRPC.BindAddress` is reachable.
///
/// # Errors
///
/// Returns an error string when the address cannot be parsed, the connection
/// fails or the attempt exceeds 5 seconds.
pub(crate) async fn Fn() -> Result<AirServiceProvider, String> {
	let BindAddress = ResolveDaemonAddress().await;

	let address = format!("http://{}", BindAddress);

	match tokio::time::timeout(
		Duration::from_secs(5),
		AirServiceProvider::new(address),
	)
	.await
	{
		Ok(Ok(provider)) => Ok(provider),

		Ok(Err(e)) => Err(e.to_string()),

		Err(_) => {
			Err(format!("Timed out connecting to daemon at {}", BindAddress))
		},
	}
}

use crate::{
	Support::Address::ResolveDaemonAddress::Fn as ResolveDaemonAddress,
	*,
};
