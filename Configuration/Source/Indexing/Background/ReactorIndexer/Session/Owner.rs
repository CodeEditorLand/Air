//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner: the single owner of background indexing state and jobs

/// The single owner of background indexing state and jobs.
pub(in crate::Indexing::Runtime::Background::ReactorIndexer) struct Struct {
	/// Normalized bounds and deadlines.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer) Options: Options,

	/// Shared context supplying application state, the file index, the
	/// corruption flag and the indexing semaphore.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer) Context: Arc<BackgroundIndexerContext>,

	/// Operation runtime while the owner is alive.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer) Operations: Option<Operations<Report, String>>,

	/// Forwarding proactor task while the owner is alive.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer) Forward_Task: Option<tokio::task::JoinHandle<()>>,

	/// Self-handle slot filled after `spawn`; timers clone from it and the
	/// watcher callback sends `Observe` through it.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer) Actor_Slot: Actor_Slot,

	/// Observations refused by the watcher callback because the mailbox was
	/// full (read into the published counters).
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer) Observation_Overflow: Arc<AtomicU64>,

	/// Newest immutable snapshot cell.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer) View: Latest<Arc<Snapshot>>,

	/// Live flights keyed by generational operation key.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer) In_Flight: BBTreeMap<RequestKey, Flight>,

	/// Coalesced pending path changes owned by the shared debounce coalescer.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer) Pending: Hosted::Debounce::Coalescer<PathBuf, FileChangeType>,

	/// Effective settings from the last `Start`/`Reconfigure`.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer) Settings: Index_Settings,

	/// Current run generation.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer) Generation: u64,

	/// Number of `Start` calls handled so far.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer) Starts: u64,

	/// Whether a run generation is active.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer) Running: bool,

	/// Whether the owner reached its terminal shutdown.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer) Closed: bool,

	/// Installed watcher, when running.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer) Watcher: Option<Arc<Watcher_Slot>>,

	/// Whether the installed watcher is live.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer) Watcher_Running: bool,

	/// Owned debounce and periodic timers.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer) Timers: Timers,

	/// Bounded outcome ledger.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer) Ledger: Ring<Record>,

	/// Lifecycle counters.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer) Counters: Counters,
}

#[path = "Owner/View.rs"]
pub mod View;

#[path = "Owner/Timer.rs"]
pub mod Timer;

#[path = "Owner/Admission.rs"]
pub mod Admission;

#[path = "Owner/Pending.rs"]
pub mod Pending;

#[path = "Owner/Command.rs"]
pub mod Command;

#[path = "Owner/Tick.rs"]
pub mod Tick;

#[path = "Owner/Completion.rs"]
pub mod Completion;

#[path = "Owner/Close_Watcher.rs"]
pub mod Close_Watcher;

#[path = "Owner/ImplReactor.rs"]
pub mod ImplReactor;

use std::{
	path::PathBuf,
	sync::{
		Arc,
		atomic::AtomicU64,
	},
};

use bbtree::unsync::BBTreeMap;

use ::Reactor::{
	Latest,
	Operations,
	RequestKey,
	Ring,
};

use crate::Indexing::Background::Max::BackgroundIndexerContext::MaxBackgroundIndexerContext as BackgroundIndexerContext;
use crate::Indexing::Background::ReactorIndexer::{
	Outcome::{
		Record::Struct as Record,
		Report::Struct as Report,
	},
	Session::{
		Actor_Slot::Type as Actor_Slot,
		Flight::Struct as Flight,
		Timers::Struct as Timers,
		Watcher_Slot::Struct as Watcher_Slot,
	},
	View::{
		Counters::Struct as Counters,
		Index_Settings::Struct as Index_Settings,
		Options::Struct as Options,
		Snapshot::Struct as Snapshot,
	},
};
use crate::Indexing::Watch::Handle::FileChangeType::HandleFileChangeType as FileChangeType;
