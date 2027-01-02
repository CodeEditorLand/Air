//! # LibraryAir::Indexing::Background::ReactorIndexer::Protocol::Command: typed commands accepted by the owner actor

/// Typed commands accepted by the owner actor.
pub enum Enum {
	/// Start a run generation with the given settings.
	Start {
		Settings: Index_Settings,

		Reply: oneshot::Sender<Result<u64, String>>,
	},

	/// Stop the active run generation.
	Stop { Reply: oneshot::Sender<Stop_Reply> },

	/// Replace settings without advancing the generation.
	Reconfigure {
		Settings: Index_Settings,

		Reply: oneshot::Sender<Result<Index_Settings, String>>,
	},

	/// Index one file and await its report.
	IndexFile { Path: PathBuf, Reply: oneshot::Sender<Result<Report, String>> },

	/// Index a batch of paths and await its report.
	IndexBatch {
		Paths: Vec<PathBuf>,

		Reply: oneshot::Sender<Result<Report, String>>,
	},

	/// Flush every pending debounced change as one batch and await its report.
	Drain { Reply: oneshot::Sender<Result<Report, String>> },

	/// Graceful terminal shutdown; `Reply` is `None` for the drop-initiated
	/// best-effort shutdown.
	Shutdown { Reply: Option<oneshot::Sender<Stop_Reply>> },

	/// Internal completion routed from the forwarding proactor.
	Completed(Completion<Report, String>),

	/// Internal observation sent non-blockingly by the watcher callback.
	Observe { Changes: Vec<Observation> },

	/// Internal debounce timer firing for a generation.
	Debounce_Tick { Generation: u64 },

	/// Internal periodic timer firing for a generation.
	Periodic_Tick { Generation: u64 },
}

use std::path::PathBuf;

use ::Reactor::Completion;
use tokio::sync::oneshot;

use crate::Indexing::Background::ReactorIndexer::Outcome::Report::Struct as Report;
use crate::Indexing::Background::ReactorIndexer::Protocol::Observation::Struct as Observation;
use crate::Indexing::Background::ReactorIndexer::Session::Stop_Reply::Struct as Stop_Reply;
use crate::Indexing::Background::ReactorIndexer::View::Index_Settings::Struct as Index_Settings;
