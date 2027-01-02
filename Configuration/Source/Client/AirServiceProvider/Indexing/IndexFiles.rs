//! # LibraryAir::Client::AirServiceProvider::Indexing::IndexFiles: start an index pass
//!
//! ## Contract
//!
//! - `IndexFiles(<Path>, <Patterns>, <ExcludePatterns>, <MaxDepth>) ->
//!   Result<IndexInfo::DTOIndexInfo, AirError>`: generates a request id and
//!   forwards an index pass under `<Path>` with include/exclude globs and a
//!   depth bound.
//! - Refuses by forwarding the client's `AirError` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `<ExcludePatterns>` and `<MaxDepth>` are forwarded unchanged; the daemon
//!   owns their interpretation: excluded names/subtrees are skipped and
//!   `max_depth` bounds recursion below the root, where `0` keeps the default
//!   bound of 10.

impl AirServiceProvider {
	/// Indexes files under `path`. `patterns` includes globs to match;
	/// `exclude_patterns` filters out matching file names or directory
	/// subtrees. `max_depth` bounds recursion below `path`; `0` keeps the
	/// daemon's default bound of 10.
	///
	/// # Errors
	///
	/// Returns the client's `AirError` when the RPC fails.
	pub async fn IndexFiles(
		&self,

		path: String,

		patterns: Vec<String>,

		exclude_patterns: Vec<String>,

		max_depth: u32,
	) -> Result<IndexInfo::DTOIndexInfo, AirError> {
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

use crate::{
	AirError,
	Client::{
		AirClient::DTO::IndexInfo,
		AirServiceProvider::ClientAirServiceProvider as AirServiceProvider,
	},
	dev_log,
};
