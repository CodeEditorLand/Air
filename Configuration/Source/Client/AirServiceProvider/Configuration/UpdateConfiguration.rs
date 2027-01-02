//! # LibraryAir::Client::AirServiceProvider::Configuration::UpdateConfiguration: patch a section
//!
//! ## Contract
//!
//! - `UpdateConfiguration(<Section>, <Updates>) -> Result<(), AirError>`:
//!   generates a request id and writes the key/value pairs in `<Updates>` to
//!   `<Section>`, leaving keys not in `<Updates>` untouched.
//! - Refuses by forwarding the client's `AirError`, including
//!   `AirError::Configuration` when the daemon reports failure (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Keys and values are forwarded without local validation.

impl AirServiceProvider {
	/// Writes the key/value pairs in `updates` to the named
	/// configuration section. Keys not in `updates` are left
	/// untouched.
	///
	/// # Errors
	///
	/// Returns the client's `AirError` when the RPC fails or the daemon reports
	/// failure.
	pub async fn UpdateConfiguration(
		&self,

		section: String,

		updates: BBTreeMap<String, String>,
	) -> Result<(), AirError> {
		let RequestID = crate::Utility::GenerateRequestID();

		dev_log!(
			"grpc",
			"[AirServiceProvider] UpdateConfiguration (request_id: {}, \
			 section: {})",
			RequestID,
			section
		);

		self.client.UpdateConfiguration(RequestID, section, updates).await
	}
}

use bbtree::unsync::BBTreeMap;

use crate::{
	AirError,
	Client::AirServiceProvider::ClientAirServiceProvider as AirServiceProvider,
	dev_log,
};
