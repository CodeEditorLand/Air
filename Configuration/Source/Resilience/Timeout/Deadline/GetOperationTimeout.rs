impl ResilienceTimeout {

	/// Return the operation timeout.
	pub fn GetOperationTimeout(&self) -> Duration { self.operation_timeout }
}

use std::time::{Duration, Instant};

use crate::{Resilience::Timeout::ResilienceTimeout, dev_log};
