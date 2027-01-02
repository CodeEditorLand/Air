//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Job: one admitted job payload

/// One admitted job payload.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Enum {
	/// Start the watcher over the given paths.
	Watch { Paths: Vec<PathBuf> },

	/// Index one file.
	File { Path: PathBuf },

	/// Index a batch of paths.
	Batch { Paths: Vec<PathBuf> },

	/// Re-scan the configured index directories.
	Scan,
}

#[path = "Job/Kind.rs"]
pub mod Kind;

use std::path::PathBuf;
