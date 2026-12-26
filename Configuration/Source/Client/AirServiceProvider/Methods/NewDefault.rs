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

use crate::{
	AirError,
	Client::{
		AirClient::{
			DefaultAirServerAddress::Const as DefaultAirServerAddress,
			Struct as AirClient,
		},
		AirServiceProvider::Struct,
	},
	dev_log,
};
