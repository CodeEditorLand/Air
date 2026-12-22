//! # LibraryAir::Resilience::BulkheadConfig: bulkhead limits
//!
//! ## Contract
//!
//! - `BulkheadConfig { max_concurrent, max_queue, timeout_secs }`: serializable
//!   bulkhead limits with field names as serde keys.
//! - `Default::default() -> Self`: 10 concurrent requests, 100 queued requests
//!   and a 30 s timeout.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `BulkheadExecutor` owns
//!   enforcement.
//! - No value is validated here; zero limits are accepted by construction and
//!   only rejected by `BulkheadExecutor::ValidateConfig`.

use serde::{Deserialize, Serialize};

/// Bulkhead configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BulkheadConfig {

	/// Maximum concurrent requests; default 10.
	pub max_concurrent:usize,

	/// Maximum queue size; default 100.
	pub max_queue:usize,

	/// Timeout in seconds for permit acquisition and execution; default 30.
	pub timeout_secs:u64,
}

impl Default for BulkheadConfig {

	/// Return the default bulkhead limits: 10 concurrent, 100 queued, 30 s.
	fn default() -> Self {
		Self { max_concurrent:10, max_queue:100, timeout_secs:30 }
	}
}
