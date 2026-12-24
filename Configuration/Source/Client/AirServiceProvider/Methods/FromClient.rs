use std::sync::Arc;
use crate::AirError;
use crate::Client::AirClient::Struct as AirClient;
use crate::Client::AirClient::DefaultAirServerAddress::Const as DefaultAirServerAddress;
use crate::dev_log;
use crate::Client::AirServiceProvider::Struct;

impl Struct {
	/// Wraps an existing [`AirClient`] handle. Useful when the gRPC
	/// channel is created elsewhere or shared with a non-provider call
	/// site.
	pub fn FromClient(Client:Arc<AirClient>) -> Self {
		dev_log!(
			"grpc",
			"[AirServiceProvider] Creating AirServiceProvider from existing \
			 client"
		);

		Self { client:Client }
	}
}
