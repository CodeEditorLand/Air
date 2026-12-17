//! # Air::Client::AirServiceProvider::GetConfiguration: read a section
//!
//! ## What this is
//!
//! Reads a configuration section as a key/value map (common sections
//! `"grpc"`, `"authentication"`, `"updates"`) with a generated request id and
//! a dev-log line.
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
	/// Reads a configuration section as a key/value map. Common
	/// sections: `"grpc"`, `"authentication"`, `"updates"`.
	pub async fn GetConfiguration(
		&self,

		section:String,
	) -> Result<HashMap<String, String>, AirError> {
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
