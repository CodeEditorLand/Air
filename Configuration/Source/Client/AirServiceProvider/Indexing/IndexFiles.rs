//! # LibraryAir::Client::AirServiceProvider::IndexFiles: start an index pass
//!
//! ## Contract
//!
//! - `IndexFiles(<Path>, <Patterns>, <ExcludePatterns>, <MaxDepth>) ->
//!   Result<IndexInfo::Struct, AirError>`: generates a request id and forwards
//!   an index pass under `<Path>` with include/exclude globs and a depth bound.
//! - Refuses by forwarding the client's `AirError` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `<ExcludePatterns>` and `<MaxDepth>` are forwarded unchanged; the daemon
//!   owns their interpretation and currently ignores both, so `max_depth` of
//!   `0` is not a defined "unlimited" or "root-only" bound here.

use crate::AirError;
use crate::Client::AirClient::Dto::IndexInfo;
use crate::Client::AirServiceProvider::Struct as AirServiceProvider;
use crate::dev_log;

impl AirServiceProvider {
	/// Indexes files under `path`. `patterns` includes globs to match;
	/// `exclude_patterns` filters those out. `max_depth` is forwarded to the
	/// daemon, which currently ignores it and `exclude_patterns`.
	///
	/// # Errors
	///
	/// Returns the client's `AirError` when the RPC fails.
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
