//! # LibraryAir::Indexing::Background::ReactorIndexer::Protocol::Event: typed transition event emitted through the actor outbox

/// Typed transition event emitted through the actor outbox.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Enum {
	/// A run generation started.
	Started { Generation: u64, Enabled: bool },

	/// One job was admitted with its generational key.
	Started_Job { Op: RequestKey, Job: Job_Kind, Generation: u64 },

	/// One job settled.
	Settled {
		Op: RequestKey,

		Kind: Record_Kind,

		Job: Job_Kind,

		Generation: u64,

		Files_Indexed: usize,

		Failures: usize,

		Message: Option<String>,
	},

	/// A completion for a missing or superseded operation was rejected.
	Stale { Op: RequestKey },

	/// An admission was refused (capacity, corruption or shutdown).
	Rejected { Job: Job_Kind, Generation: u64 },

	/// A duplicate `IndexFile` request joined a live flight.
	Coalesced { Op: RequestKey, Job: Job_Kind },

	/// Settings were replaced without advancing the generation.
	Reconfigured { Generation: u64, Enabled: bool },

	/// The run stopped; `Cancelled` counts superseded flights.
	Stopped { Generation: u64, Cancelled: usize },

	/// The owner shut down.
	Shutdown { Generation: u64, Cancelled: usize },
}

use ::Reactor::RequestKey;

use crate::Indexing::Background::ReactorIndexer::Vocabulary::{
	Job_Kind::Enum as Job_Kind,
	Record_Kind::Enum as Record_Kind,
};
