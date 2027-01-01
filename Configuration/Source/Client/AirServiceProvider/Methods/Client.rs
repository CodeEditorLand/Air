impl ClientAirServiceProvider {

	/// Shared reference to the underlying client.
	pub fn Client(&self) -> &Arc<AirClient> { &self.client }
}

use std::sync::Arc;

use crate::{
	AirError,
	Client::{
		AirClient::{
			DefaultAirServerAddress::Const as DefaultAirServerAddress,
			ClientAirClient as AirClient,
		},
		AirServiceProvider::ClientAirServiceProvider,
	},
	dev_log,
};
