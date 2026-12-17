//! # Air::Client::AirServiceProvider::Authenticate: authenticate a user
//!
//! ## What this is
//!
//! Authenticates a user against the named provider (`github`, `gitlab`,
//! `microsoft`, ...) through the client and surfaces the session token, with
//! a generated request id and a dev-log line.
//!
//! ## What it refuses
//!
//! - Nothing locally: returns the client's `AirError` on failure.

use crate::{
	AirError,
	Client::AirServiceProvider::AirServiceProvider,
	dev_log,
};

impl AirServiceProvider {
	/// Authenticates a user against the named provider (`"github"`,
	/// `"gitlab"`, `"microsoft"`, ...) and returns the session token on
	/// success.
	pub async fn Authenticate(
		&self,

		username:String,

		password:String,

		provider:String,
	) -> Result<String, AirError> {
		let RequestID = crate::Utility::GenerateRequestID();

		dev_log!(
			"grpc",
			"[AirServiceProvider] Authenticate (request_id: {})",
			RequestID
		);

		self.client.Authenticate(RequestID, username, password, provider).await
	}
}
