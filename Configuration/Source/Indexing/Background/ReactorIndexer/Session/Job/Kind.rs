//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Job::Kind: the closed job-kind label used in ledger rows and events

impl super::Enum {
	/// The closed job-kind label used in ledger rows and events.
	pub fn Kind(&self) -> Job_Kind {
		match self {
			Job::Watch { .. } => Job_Kind::Watch,

			Job::File { .. } => Job_Kind::File,

			Job::Batch { .. } => Job_Kind::Batch,

			Job::Scan => Job_Kind::Scan,
		}
	}
}

use super::Enum as Job;

use crate::Indexing::Background::ReactorIndexer::Vocabulary::Job_Kind::Enum as Job_Kind;
