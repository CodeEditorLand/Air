impl ClientAirServiceProvider {

	/// Address string the underlying client was created with.
	pub fn Address(&self) -> &str { self.client.address() }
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
