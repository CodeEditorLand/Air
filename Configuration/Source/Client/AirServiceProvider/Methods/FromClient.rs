//! # LibraryAir::Client::AirServiceProvider::Methods::FromClient: wraps an existing [`AirClient`] handle

impl ClientAirServiceProvider {
	/// Wraps an existing [`AirClient`] handle. Useful when the gRPC
	/// channel is created elsewhere or shared with a non-provider call
	/// site.
	pub fn FromClient(Client: Arc<AirClient>) -> Self {
		dev_log!(
			"grpc",
			"[AirServiceProvider] Creating AirServiceProvider from existing \
			 client"
		);

		Self { client: Client }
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
