//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::Pending::Reset_Pending: recreate the shared pending coalescer with the current bounds

impl super::super::Struct {
	/// Recreate the shared pending coalescer with the current bounds, dropping
	/// every pending path.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer::Session::Owner) fn Reset_Pending(
		&mut self,
	) {
		let Clock = self.Pending.Clock();

		self.Pending = Hosted::Debounce::Coalescer::With_Clock(
			Hosted::Debounce::Options::New(
				self.Options.Debounce,
				self.Options.Max_Pending,
			),
			Clock,
		);
	}
}
