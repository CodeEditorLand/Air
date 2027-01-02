//! # LibraryAir::Resilience::Timeout::Remaining::Remaining: time remaining until the global deadline, or `None` if none is set; returns `Some(0)` once the deadline has passed

impl ResilienceTimeout {
	/// Time remaining until the global deadline, or `None` if none is set;
	/// returns `Some(0)` once the deadline has passed.
	pub fn remaining(&self) -> Option<Duration> {
		self.global_deadline.map(|deadline| self.Clock.Remaining(deadline))
	}
}

use std::time::Duration;

use Hosted::Time::Clock as _;

use crate::{Resilience::Timeout::ResilienceTimeout, dev_log};
