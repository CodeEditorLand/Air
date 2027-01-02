//! # LibraryAir::Resilience::Retry::RetryBudget: per-service retry budget: tracks attempt timestamps and enforces the calls-per-minute cap from `RetryPolicy::BudgetPerMinute`

#[path = "RetryBudget/New.rs"]
pub mod New;

#[path = "RetryBudget/CanRetry.rs"]
pub mod CanRetry;

/// Per-service retry budget: tracks attempt timestamps and enforces the
/// calls-per-minute cap from `RetryPolicy::BudgetPerMinute`.
#[derive(Clone)]
pub struct RetryRetryBudget {
	/// Monotonic uptime timestamps of attempts within the last minute.
	Attempts: Vec<Duration>,

	/// Maximum attempts allowed per minute.
	MaxPerMinute: u32,

	/// Injected monotonic clock for the attempt window.
	Clock: Arc<dyn Hosted::Time::Clock>,
}

impl std::fmt::Debug for RetryRetryBudget {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter
			.debug_struct("Struct")
			.field("Attempts", &self.Attempts)
			.field("MaxPerMinute", &self.MaxPerMinute)
			.finish()
	}
}

use std::{sync::Arc, time::Duration};

use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;

use crate::dev_log;
