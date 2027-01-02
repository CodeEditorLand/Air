//! # LibraryAir::Client::AirServiceProvider::Methods::Client: shared reference to the underlying client

impl ClientAirServiceProvider {
	/// Shared reference to the underlying client.
	pub fn Client(&self) -> &Arc<AirClient> { &self.client }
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
