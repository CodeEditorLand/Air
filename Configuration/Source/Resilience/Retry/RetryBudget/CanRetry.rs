impl Struct {
	/// Drop attempts older than 60 s; record now and return `true` when under
	/// the cap, otherwise return `false`.
	pub fn CanRetry(&mut self) -> bool {
		let Now = Instant::now();

		let OneMinuteAgo = Now - Duration::from_secs(60);

		self.Attempts.retain(|&attempt| attempt > OneMinuteAgo);

		if self.Attempts.len() < self.MaxPerMinute as usize {
			self.Attempts.push(Now);

			true
		} else {
			false
		}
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
