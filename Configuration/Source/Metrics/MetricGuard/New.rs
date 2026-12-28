impl Struct {

	/// Create a guard with `current` and ceiling `max`.
	pub(crate) fn new(current:u64, max:u64) -> Self { Self { current, max } }
}

use crate::{Metrics::MetricGuard::Struct, dev_log};
