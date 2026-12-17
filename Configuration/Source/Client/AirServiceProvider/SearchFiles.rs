//! # Air::Client::AirServiceProvider::SearchFiles: full-text search
//!
//! ## What this is
//!
//! Queries Air's full-text index for a query under a path (`max_results` of 0
//! is unlimited) with a generated request id and a dev-log line.
//!
//! ## What it refuses
//!
//! - Nothing locally: returns the client's `AirError` on failure.

use crate::{
	AirError,
	Client::{AirClient::FileResult, AirServiceProvider::AirServiceProvider},
	dev_log,
};

impl AirServiceProvider {
	/// Searches for `query` under `path`. `max_results` of `0` is
	/// unlimited.
	pub async fn SearchFiles(
		&self,

		query:String,

		path:String,

		max_results:u32,
	) -> Result<Vec<FileResult::Struct>, AirError> {
		let RequestID = crate::Utility::GenerateRequestID();

		dev_log!(
			"grpc",
			"[AirServiceProvider] SearchFiles (request_id: {}, query: {})",
			RequestID,
			query
		);

		self.client.SearchFiles(RequestID, query, path, max_results).await
	}
}
