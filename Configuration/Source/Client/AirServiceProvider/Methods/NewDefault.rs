impl Struct {
	/// Connects using [`DefaultAirServerAddress`].
	///
	/// # Errors
	///
	/// Returns `AirError::Validation` or `AirError::Network` from
	/// [`AirClient::new`].
	pub async fn NewDefault() -> Result<Self, AirError> {
		Self::new(DefaultAirServerAddress.to_string()).await
	}
}

use std::sync::Arc;
use crate::AirError;
use crate::Client::AirClient::Struct as AirClient;
use crate::Client::AirClient::DefaultAirServerAddress::Const as DefaultAirServerAddress;
use crate::dev_log;
use crate::Client::AirServiceProvider::Struct;
