//! # Air::Client::AirServiceProvider::UpdateConfiguration: patch a section
//!
//! ## What this is
//!
//! Writes the given key/value pairs to a configuration section, leaving keys
//! not in `updates` untouched, with a generated request id and a dev-log
//! line.
//!
//! ## What it refuses
//!
//! - Nothing locally: returns the client's `AirError` on failure.

use std::collections::HashMap;

use crate::{
	AirError,
	Client::AirServiceProvider::AirServiceProvider,
	dev_log,
};

impl AirServiceProvider {
	/// Writes the key/value pairs in `updates` to the named
	/// configuration section. Keys not in `updates` are left
	/// untouched.
	pub async fn UpdateConfiguration(
		&self,

		section:String,

		updates:HashMap<String, String>,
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
