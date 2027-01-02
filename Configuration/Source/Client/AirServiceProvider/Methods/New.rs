//! # LibraryAir::Client::AirServiceProvider::Methods::New: connects to the Air daemon at `address` and returns a ready-to-use provider

impl ClientAirServiceProvider {
	/// Connects to the Air daemon at `address` and returns a ready-to-use
	/// provider.
	///
	/// # Errors
	///
	/// Returns `AirError::Validation` when `address` is malformed and
	/// `AirError::Network` when the connection attempt fails; forwards errors
	/// from [`AirClient::new`].
	pub async fn new(address: String) -> Result<Self, AirError> {
		dev_log!(
			"grpc",
			"[AirServiceProvider] Creating AirServiceProvider at: {}",
			address
		);

		dev_log!(
			"grpc",
			"[AirServiceProvider] AirServiceProvider created successfully"
		);

		Ok(Self { client: Arc::new(AirClient::new(&address).await?) })
	}
}

use std::sync::Arc;

use crate::{
	AirError,
	Client::{
		AirClient::{
			ClientAirClient as AirClient,
			DefaultAirServerAddress::Const as DefaultAirServerAddress,
		},
		AirServiceProvider::ClientAirServiceProvider,
	},
	dev_log,
};
