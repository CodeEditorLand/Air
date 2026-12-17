//! # Air::Client::AirServiceProvider::IndexFiles: start an index pass
//!
//! ## What this is
//!
//! Starts an index pass under `path` with include/exclude globs (`max_depth`
//! of 0 is unlimited), using a generated request id and a dev-log line.
//!
//! ## What it refuses
//!
//! - Nothing locally: returns the client's `AirError` on failure.

use crate::{
	AirError,
	Client::{AirClient::IndexInfo, AirServiceProvider::AirServiceProvider},
	dev_log,
};

impl AirServiceProvider {
	/// Indexes files under `path`. `patterns` includes globs to match;
	/// `exclude_patterns` filters those out. `max_depth` of `0` is
	/// unlimited.
	pub async fn IndexFiles(
		&self,

		path:String,

		patterns:Vec<String>,

		exclude_patterns:Vec<String>,

		max_depth:u32,
	) -> Result<IndexInfo::Struct, AirError> {
		let RequestID = crate::Utility::GenerateRequestID();

		dev_log!(
			"grpc",
			"[AirServiceProvider] IndexFiles (request_id: {}, path: {})",
			RequestID,
			path
		);

		self.client
			.IndexFiles(RequestID, path, patterns, exclude_patterns, max_depth)
			.await
	}
}
