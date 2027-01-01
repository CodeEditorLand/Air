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

#[path = "BulkheadConfig/ImplDefault.rs"]
pub mod ImplDefault;

/// Bulkhead configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BulkheadConfiguration {
	/// Maximum concurrent requests; default 10.
	pub max_concurrent: usize,

	/// Maximum queue size; default 100.
	pub max_queue: usize,

	/// Timeout in seconds for permit acquisition and execution; default 30.
	pub timeout_secs: u64,
}

use serde::{Deserialize, Serialize};
