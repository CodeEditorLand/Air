impl Struct {
	/// Create a guard with `current` and ceiling `max`.
	pub(crate) fn new(current:u64, max:u64) -> Self { Self { current, max } }
}

use crate::dev_log;
use crate::Metrics::MetricGuard::Struct;
