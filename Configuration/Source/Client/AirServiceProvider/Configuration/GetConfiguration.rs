//! # LibraryAir::Client::AirServiceProvider::Configuration::GetConfiguration: read a section
//!
//! ## Contract
//!
//! - `GetConfiguration(<Section>) -> Result<BBTreeMap<String, String>,
//!   AirError>`: generates a request id and reads `<Section>` as a key/value
//!   map (common sections: `"grpc"`, `"authentication"`, `"updates"`).
//! - Refuses by forwarding the client's `AirError` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Section names are forwarded without local validation.

impl AirServiceProvider {
	/// Reads a configuration section as a key/value map. Common
	/// sections: `"grpc"`, `"authentication"`, `"updates"`.
	///
	/// # Errors
	///
	/// Returns the client's `AirError` when the RPC fails.
	pub async fn GetConfiguration(
		&self,

		section: String,
	) -> Result<BBTreeMap<String, String>, AirError> {
		let RequestID = crate::Utility::GenerateRequestID();

		dev_log!(
			"grpc",
			"[AirServiceProvider] GetConfiguration (request_id: {}, section: \
			 {})",
			RequestID,
			section
		);

		self.client.GetConfiguration(RequestID, section).await
	}
}

use bbtree::unsync::BBTreeMap;

use crate::{
	AirError,
	Client::AirServiceProvider::ClientAirServiceProvider as AirServiceProvider,
	dev_log,
};
