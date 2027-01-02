//! # LibraryAir::Resilience::Timeout::Deadline::DeadlinePassed: `true` when the global deadline has passed

impl ResilienceTimeout {
	/// `true` when the global deadline has passed.
	pub fn DeadlinePassed(&self) -> bool {
		self.global_deadline
			.map_or(false, |deadline| self.Clock.Expired(deadline))
	}
}

use std::time::Duration;

use Hosted::Time::Clock as _;

use crate::{Resilience::Timeout::ResilienceTimeout, dev_log};
