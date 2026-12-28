#[path = "RetryBudget/New.rs"]
pub mod New;

#[path = "RetryBudget/CanRetry.rs"]
pub mod CanRetry;

/// Per-service retry budget: tracks attempt timestamps and enforces the
/// calls-per-minute cap from `RetryPolicy::BudgetPerMinute`.
#[derive(Debug, Clone)]
pub struct Struct {

	/// Timestamps of attempts within the last minute.
	Attempts:Vec<Instant>,

	/// Maximum attempts allowed per minute.
	MaxPerMinute:u32,
}

use std::{
	collections::HashMap,
	sync::Arc,
	time::{Duration, Instant},
};

use bbtree::BBTreeMap;

use serde::{Deserialize, Serialize};

use tokio::sync::broadcast;

use crate::dev_log;
