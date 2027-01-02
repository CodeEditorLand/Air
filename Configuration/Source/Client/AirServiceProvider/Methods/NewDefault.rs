//! # LibraryAir::Client::AirServiceProvider::Methods::NewDefault: connects using [`DefaultAirServerAddress`]

impl ClientAirServiceProvider {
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
			ClientAirClient as AirClient,
			DefaultAirServerAddress::Const as DefaultAirServerAddress,
		},
		AirServiceProvider::ClientAirServiceProvider,
	},
	dev_log,
};
