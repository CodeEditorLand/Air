//! # LibraryAir::Indexing::Background::ReactorIndexer::Worker::Run_Job: run one job to its typed result on the operation task

/// Run one job to its typed result on the operation task.
pub(in crate::Indexing::Runtime::Background::ReactorIndexer) async fn Fn(
	Context: Arc<BackgroundIndexerContext>,

	Job: Job,

	Slot: Actor_Slot,

	Overflow: Arc<AtomicU64>,

	Generation: u64,
) -> Result<Report, String> {
	match Job {
		Job::Watch { Paths } => {
			Watch_Paths(Context, Paths, Slot, Overflow, Generation).await
		},

		Job::File { Path } => Index_One(&Context, Path, Generation).await,

		Job::Batch { Paths } => Index_Many(&Context, Paths, Generation).await,

		Job::Scan => Scan_Configured(&Context, Generation).await,
	}
}

use std::sync::{
	Arc,
	atomic::AtomicU64,
};

use crate::Indexing::Background::{
	Max::BackgroundIndexerContext::MaxBackgroundIndexerContext as BackgroundIndexerContext,
	ReactorIndexer::{
		Outcome::Report::Struct as Report,
		Session::{
			Actor_Slot::Type as Actor_Slot,
			Job::Enum as Job,
		},
		Worker::{
			Index_Many::Fn as Index_Many,
			Index_One::Fn as Index_One,
			Scan_Configured::Fn as Scan_Configured,
			Watch_Paths::Fn as Watch_Paths,
		},
	},
};
