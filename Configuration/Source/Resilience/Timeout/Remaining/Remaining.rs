impl Struct {
	/// Time remaining until the global deadline, or `None` if none is set;
	/// returns `Some(0)` once the deadline has passed.
	pub fn remaining(&self) -> Option<Duration> {
		self.global_deadline
			.map(|deadline| self.Clock.Remaining(deadline))
	}
}

use Hosted::Time::Clock as _;

use std::time::Duration;

use crate::{Resilience::Timeout::Struct, dev_log};
