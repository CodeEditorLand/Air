//! # Air::Resilience::BulkheadConfig: bulkhead limits
//!
//! ## What this is
//!
//! The serializable bulkhead configuration: maximum concurrent requests,
//! maximum queue size and permit timeout (defaults 10 / 100 / 30 s).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the bulkhead
//!   owns enforcement.

use serde::{Deserialize, Serialize};

/// Bulkhead configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BulkheadConfig {
	/// Maximum concurrent requests
	pub max_concurrent:usize,

	/// Maximum queue size
	pub max_queue:usize,

	/// Request timeout (in seconds)
	pub timeout_secs:u64,
}

impl Default for BulkheadConfig {
	fn default() -> Self {
		Self { max_concurrent:10, max_queue:100, timeout_secs:30 }
	}
}
