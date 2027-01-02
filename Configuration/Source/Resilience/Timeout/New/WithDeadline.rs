//! # LibraryAir::Resilience::Timeout::New::WithDeadline: create with both a global deadline and an operation timeout

impl ResilienceTimeout {
	/// Create with both a global deadline and an operation timeout.
	pub fn WithDeadline(
		global_deadline: Duration,

		operation_timeout: Duration,

		Clock: Arc<dyn Hosted::Time::Clock>,
	) -> Self {
		Self {
			Clock,

			global_deadline: Some(global_deadline),

			operation_timeout,
		}
	}
}

use std::{sync::Arc, time::Duration};

use crate::{Resilience::Timeout::ResilienceTimeout, dev_log};
