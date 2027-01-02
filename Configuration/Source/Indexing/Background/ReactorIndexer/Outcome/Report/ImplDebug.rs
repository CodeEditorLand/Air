//! # LibraryAir::Indexing::Background::ReactorIndexer::Outcome::Report::ImplDebug: Debug summary of one job report

impl std::fmt::Debug for super::Struct {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter
			.debug_struct("Report")
			.field("Kind", &self.Kind)
			.field("Generation", &self.Generation)
			.field("Files_Indexed", &self.Files_Indexed)
			.field("Files_Removed", &self.Files_Removed)
			.field("Failures", &self.Failures)
			.field("Watched_Paths", &self.Watched_Paths)
			.field("Skipped_Paths", &self.Skipped_Paths)
			.field("Has_Watcher", &self.Watcher.is_some())
			.finish()
	}
}
