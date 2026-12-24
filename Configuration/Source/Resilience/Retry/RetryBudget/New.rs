impl Struct {
	/// Create an empty budget allowing `MaxPerMinute` attempts per minute.
	pub fn new(MaxPerMinute:u32) -> Self {
		Self { Attempts:Vec::new(), MaxPerMinute }
	}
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
use crate::Resilience::Retry::RetryBudget::Struct;
