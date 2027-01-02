//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::Timer::Arm_Debounce_If_Needed: arm the single debounce timer when none is armed and no pending entry is already aged

impl super::super::Struct {
	/// Arm the single debounce timer when none is armed and no pending entry is
	/// already aged. An already-aged entry is waiting for a permit and is
	/// retried by the next job completion (`Settle`), never by a spin timer.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer::Session::Owner) fn Arm_Debounce_If_Needed(
		&mut self,
	) {
		if self.Timers.Debounce.as_ref().is_some_and(|Task| !Task.is_finished())
		{
			return;
		}

		let Some(Arm) = self.Pending.Arm_After() else {
			return;
		};

		if Arm.Delay.is_zero() {
			return;
		}

		self.Schedule_Debounce(Arm.Delay);
	}
}
