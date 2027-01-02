//! # LibraryAir::Resilience::Timeout::New::New: create with an operation-scoped timeout and no global deadline

impl ResilienceTimeout {
	/// Create with an operation-scoped timeout and no global deadline.
	pub fn new(operation_timeout: Duration) -> Self {
		Self::With_Clock(
			operation_timeout,
			Arc::new(Hosted::Time::System_Clock::New()),
		)
	}

	/// Create over an injected monotonic clock with no global deadline.
	pub fn With_Clock(
		operation_timeout: Duration,

		Clock: Arc<dyn Hosted::Time::Clock>,
	) -> Self {
		Self { Clock, global_deadline: None, operation_timeout }
	}
}

use std::{sync::Arc, time::Duration};

use crate::{Resilience::Timeout::ResilienceTimeout, dev_log};
