impl Struct {
	/// `true` when the global deadline has passed.
	pub fn DeadlinePassed(&self) -> bool {
		self.global_deadline
			.map_or(false, |deadline| self.Clock.Expired(deadline))
	}
}

use Hosted::Time::Clock as _;

use std::time::Duration;

use crate::{Resilience::Timeout::Struct, dev_log};
