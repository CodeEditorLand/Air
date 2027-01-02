//! # LibraryAir::Resilience::BulkheadConfig::ImplDefault: return the default bulkhead limits: 10 concurrent, 100 queued, 30 s

impl Default for BulkheadConfiguration {
	/// Return the default bulkhead limits: 10 concurrent, 100 queued, 30 s.
	fn default() -> Self {
		Self { max_concurrent: 10, max_queue: 100, timeout_secs: 30 }
	}
}

use serde::{Deserialize, Serialize};

use crate::Resilience::BulkheadConfig::BulkheadConfiguration;
