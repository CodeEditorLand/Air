//! # LibraryAir::Indexing::Background::ReactorIndexer::Vocabulary::Job_Kind: closed job-kind vocabulary of admitted background indexing jobs

/// What kind of background indexing job an operation runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {
	/// Create and install the filesystem watcher.
	Watch,

	/// Index one file.
	File,

	/// Index a batch of changed paths.
	Batch,

	/// Re-scan the configured index directories.
	Scan,
}
