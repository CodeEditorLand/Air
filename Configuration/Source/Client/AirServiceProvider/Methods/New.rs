use std::sync::Arc;
use crate::AirError;
use crate::Client::AirClient::Struct as AirClient;
use crate::Client::AirClient::DefaultAirServerAddress::Const as DefaultAirServerAddress;
use crate::dev_log;
use crate::Client::AirServiceProvider::Struct;

impl Struct {
	/// Connects to the Air daemon at `address` and returns a ready-to-use
	/// provider.
	///
	/// # Errors
	///
	/// Returns `AirError::Validation` when `address` is malformed and
	/// `AirError::Network` when the connection attempt fails; forwards errors
	/// from [`AirClient::new`].
	pub async fn new(address:String) -> Result<Self, AirError> {
		dev_log!(
			"grpc",
			"[AirServiceProvider] Creating AirServiceProvider at: {}",
			address
		);

		dev_log!(
			"grpc",
			"[AirServiceProvider] AirServiceProvider created successfully"
		);

		Ok(Self { client:Arc::new(AirClient::new(&address).await?) })
	}
}
