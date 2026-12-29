#[path = "RetryBudget/New.rs"]
pub mod New;

#[path = "RetryBudget/CanRetry.rs"]
pub mod CanRetry;

/// Per-service retry budget: tracks attempt timestamps and enforces the
/// calls-per-minute cap from `RetryPolicy::BudgetPerMinute`.
#[derive(Clone)]
pub struct Struct {
	/// Monotonic uptime timestamps of attempts within the last minute.
	Attempts:Vec<Duration>,

	/// Maximum attempts allowed per minute.
	MaxPerMinute:u32,

	/// Injected monotonic clock for the attempt window.
	Clock:Arc<dyn Hosted::Time::Clock>,
}

impl std::fmt::Debug for Struct {
	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter
			.debug_struct("Struct")
			.field("Attempts", &self.Attempts)
			.field("MaxPerMinute", &self.MaxPerMinute)
			.finish()
	}
}

use std::{
	collections::HashMap,
	sync::Arc,
	time::Duration,
};

use bbtree::BBTreeMap;
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;

use crate::dev_log;
