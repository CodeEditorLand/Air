//! # Background::ReactorIndexer: opt-in single-owner background indexing
//!
//! ## Contract
//!
//! - Compiled only behind the `ReactorIndexing` Cargo feature; desktop
//!   `-reactor` profiles select it through their `AirFeatures` projection and
//!   Mountain's sidecar spawn publishes `LAND_REACTOR_INDEXING=1` when the
//!   Mountain binary carries `ReactorBackend`. Base profiles leave the feature
//!   off and the legacy watcher/debounce/periodic path in `Background` stays
//!   the default and is untouched when the feature is off or
//!   `LAND_REACTOR_INDEXING` is not truthy.
//! - `Start(<Options>, <Context>, <Sink>) -> Handle` spawns one `Owner` actor
//!   (the single owner of background indexing state and jobs) on the current
//!   Tokio runtime and returns its cheap cloneable `Handle`. The actor owns:
//!   the run generation, the running/closed flags, the effective settings, the
//!   watcher slot, the debounce timer, the periodic-scan timer, the pending
//!   debounced-change map, every in-flight job keyed by its generational
//!   `RequestKey`, a bounded outcome ledger and lifecycle counters. Workers
//!   mutate the shared `FileIndexRow` behind its existing `RwLock`; no other
//!   component writes it on the gated path.
//! - `Handle::Start(<Index_Settings>) -> Result<u64, String>` starts a run
//!   generation: it refuses a duplicate start, increments `Generation`, admits
//!   the watcher operation when `Indexing.Enabled` is true, schedules the
//!   periodic scan timer and replies with the new generation.
//! - `Handle::Stop() -> Result<Stop_Reply, String>` stops the run: increments
//!   `Generation` (so every timer and late completion from the stopped run is
//!   stale), aborts both owned timers, closes the watcher, clears pending
//!   changes, cancels every in-flight operation through `Operations::cancel`
//!   and replies with `{ Generation, Cancelled, Was_Running }`.
//! - `Handle::Reconfigure(<Index_Settings>) -> Result<Index_Settings, String>`
//!   replaces the settings without advancing the generation: it reschedules the
//!   periodic timer, restarts the watcher when `Watch_Paths` changed or no
//!   watcher is running, and closes the watcher and periodic timer when
//!   indexing is disabled.
//! - `Handle::IndexFile(<Path>) -> Result<Report, String>` indexes one file;
//!   duplicate in-flight requests for the same path coalesce onto the live
//!   flight (counted `Coalesced`). `Handle::IndexBatch(<Paths>)` indexes a
//!   batch. `Handle::Drain()` flushes every pending debounced change as one
//!   batch and awaits its report. `Handle::Shutdown()` performs the graceful
//!   terminal transition and awaits its reply; dropping the last `Handle` sends
//!   the same shutdown best-effort.
//! - Every job is admitted through `Reactor::Operations::try_submit_timeout`
//!   with the generational `RequestKey` and a total deadline
//!   (`Options::Timeout`); at most `Options::Max_In_Flight` jobs hold a permit.
//!   Admission refuses immediately when full (`Rejected`) or shut down; a job
//!   never waits inside the actor.
//! - Completions route through a forwarding `Proactor` into the same bounded
//!   actor mailbox; the owner removes the flight by `RequestKey` and rejects a
//!   completion whose flight is missing or whose generation is no longer
//!   current (`Stale`, recorded in the ledger, never applied).
//! - Debounced work is completion-driven: the watcher callback only `try_send`s
//!   typed `Observe` commands (mailbox overflow is counted in
//!   `Dropped_Observations`), the owner coalesces changes per path through the
//!   shared `Hosted::Debounce::Coalescer` (bounded by `Options::Max_Pending`;
//!   overflow counted in `Dropped_Changes`) and arms one owned debounce timer;
//!   when it fires the aged changes are admitted as one `Batch`, and each job
//!   completion retries the flush so aged work is admitted as soon as a permit
//!   frees.
//! - Observation: `Handle::Snapshot()` returns the newest immutable
//!   `Arc<Snapshot>` published through `Reactor::Latest` after every state
//!   transition (generation, flags, in-flight count, pending count, counters,
//!   bounded ledger and `Operations::metrics()`); `Handle::Subscribe()` yields
//!   a coalescing watch receiver of snapshots. Typed `Event`s are emitted to
//!   the sink in outbox order per command batch.
//! - `StartAll`/`StopAll`/`GetWatcherStatus` route through the handle when the
//!   feature is on and `LAND_REACTOR_INDEXING` is truthy (or, for stop/status,
//!   when a handle is already stored on the context); `StartAll` returns
//!   `Ok((None, None))` on the gated path because the handle owns the task
//!   lifetimes and `StopAll` awaits the stop reply.
//!
//! ## Limits
//!
//! - The owner must be started inside a Tokio runtime context; `Start` panics
//!   otherwise, matching `Reactor::Actor::spawn`.
//! - Starting, stopping and reconfiguring are sequential through the single
//!   command mailbox; the actor never awaits I/O in its handler. Timers are
//!   owned `JoinHandle`s aborted on stop/shutdown/reconfigure.
//! - Cancellation is cooperative at await points: an already-spawned per-file
//!   task inside a full `FileIndexer::IndexDirectory` scan finishes and its
//!   result is discarded when the scan future is dropped; the shared
//!   `FileIndexRow` write lock is released with the dropped guard.
//! - A `Scan` and an `IndexFile`/`IndexBatch` job never mutate the index
//!   concurrently (the existing `RwLock<FileIndexRow>` serializes writers), but
//!   a batch may wait on the lock behind a scan; cancellation drops that wait.
//! - Watcher observations are best-effort under mailbox saturation: overflow is
//!   counted and never silently retried. The periodic scan is skipped
//!   (`Skipped`) while corrupted, while a scan is already in flight or when
//!   every permit is taken; the next interval tick tries again.
//! - The first periodic tick fires immediately on `Start` (matching the legacy
//!   `tokio::time::interval` first tick) and every `Update_Interval`
//!   afterwards. `Update_Interval` is `UpdateIntervalMinutes.max(1) * 60`
//!   seconds.
//! - Ledger rows hold only the job kind, outcome kind, counters and message,
//!   never the path list of a batch; full reports go to the awaiting caller.

use std::{
	path::PathBuf,
	sync::{
		Arc,
		Mutex,
		atomic::{AtomicU64, Ordering},
	},
	time::Duration,
};

use ::Reactor::{
	Actor::{
		Outbox,
		Proactor as ProactorTrait,
		Reactor as ReactorTrait,
		ReactorHandle,
		spawn,
	},
	Completion,
	Latest,
	Operations,
	Outcome as Operation_Outcome,
	RequestKey,
	Ring,
	SubmitError,
	spawn_operations,
};
use tokio::sync::oneshot;

use crate::{
	ApplicationState::ApplicationState::ApplicationStateApplicationState as App_State,
	Configuration::AirConfiguration::Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
	Indexing::{
		Background::Max::BackgroundIndexerContext::MaxBackgroundIndexerContext as BackgroundIndexerContext,
		State::CreateState::Contract::FileIndex::{
			ContractFileIndex as FileIndexBody,
			FileIndexRow as FileIndex,
		},
		Watch::{
			self,
			Handle::FileChangeType::HandleFileChangeType as FileChangeType,
		},
	},
	dev_log,
};

/// Environment switch for the opt-in background indexing owner.
pub const Gate_Env: &str = "LAND_REACTOR_INDEXING";

/// Whether the opt-in background indexing owner is requested
/// (`LAND_REACTOR_INDEXING` truthy: `1`, `true`, `on`, `yes` or `enabled`).
/// Off by default, so `StartAll`/`StopAll` keep the legacy path. Desktop
/// `-reactor` profiles compile this feature and their Mountain spawn sets the
/// gate to `1`; base profiles leave both off.
pub fn Requested() -> bool {
	let Value = Hosted::Environment::Read::String(Gate_Env);

	Requested_From(Value.as_deref())
}

/// Pure truthiness rule for the runtime gate; `None` keeps the legacy path.
fn Requested_From(Value: Option<&str>) -> bool {
	Value.is_some_and(|Value| Hosted::Text::Truthy::Fn(Value))
}

/// Bounds, debounce window and deadlines of one background indexing owner.
#[derive(Clone, Debug)]
pub struct Options {
	/// Bounded command mailbox capacity (clamped `1..=4096`).
	pub Capacity: usize,

	/// Bounded completion mailbox capacity of the forwarding proactor
	/// (clamped `1..=4096`).
	pub Completion_Capacity: usize,

	/// Maximum admitted operations holding an in-flight permit
	/// (clamped `1..=64`; default `MaxWatchProcessors`, five).
	pub Max_In_Flight: usize,

	/// Total deadline of one admitted job (watch setup, single file, batch or
	/// full scan).
	pub Timeout: Duration,

	/// Bounded outcome-ledger capacity (`0..=1024`; zero retains nothing and
	/// counts every record as dropped).
	pub Ledger: usize,

	/// Debounce age cutoff before a coalesced path change becomes ready.
	pub Debounce: Duration,

	/// Maximum distinct paths retained in the pending change map
	/// (clamped `1..=65536`).
	pub Max_Pending: usize,
}

impl Default for Options {
	fn default() -> Self {
		Self {
			Capacity: 64,

			Completion_Capacity: 64,

			Max_In_Flight:
				crate::Indexing::Background::MaxWatchProcessors::Const,

			Timeout: Duration::from_secs(300),

			Ledger: 32,

			Debounce: Duration::from_millis(500),

			Max_Pending: 4096,
		}
	}
}

impl Options {
	/// Clamp every bound into its documented range.
	fn Normalized(mut self) -> Self {
		self.Capacity = self.Capacity.clamp(1, 4096);

		self.Completion_Capacity = self.Completion_Capacity.clamp(1, 4096);

		self.Max_In_Flight = self.Max_In_Flight.clamp(1, 64);

		self.Ledger = self.Ledger.min(1024);

		self.Max_Pending = self.Max_Pending.clamp(1, 65536);

		self
	}
}

/// Configuration-derived settings captured by the caller and applied through
/// `Command::Start` / `Command::Reconfigure`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Index_Settings {
	/// Whether background watching and periodic scanning are enabled.
	pub Enabled: bool,

	/// Configured index storage directory (expanded by the scan worker).
	pub Index_Directory: String,

	/// Periodic full-scan interval (`UpdateIntervalMinutes.max(1) * 60`
	/// seconds).
	pub Update_Interval: Duration,

	/// Configured include patterns for scans.
	pub File_Types: Vec<String>,

	/// Configured maximum parallel indexing operations.
	pub Max_Parallel: usize,

	/// Configured maximum indexed file size in megabytes.
	pub Max_File_Size_Mb: u32,

	/// Directories watched by the watcher operation.
	pub Watch_Paths: Vec<PathBuf>,
}

impl Default for Index_Settings {
	fn default() -> Self {
		Self {
			Enabled: false,

			Index_Directory: String::new(),

			Update_Interval: Duration::from_secs(1800),

			File_Types: Vec::new(),

			Max_Parallel: 1,

			Max_File_Size_Mb: 10,

			Watch_Paths: Vec::new(),
		}
	}
}

impl Index_Settings {
	/// Build settings from the live application configuration and the watch
	/// paths supplied by the caller.
	pub fn From_Config(
		Config: &IndexingConfig,

		Watch_Paths: Vec<PathBuf>,
	) -> Self {
		Self {
			Enabled: Config.Enabled,

			Index_Directory: Config.IndexDirectory.clone(),

			Update_Interval: Duration::from_secs(
				u64::from(Config.UpdateIntervalMinutes.max(1)) * 60,
			),

			File_Types: Config.FileTypes.clone(),

			Max_Parallel: Config.MaxParallelIndexing.max(1) as usize,

			Max_File_Size_Mb: Config.MaxFileSizeMb,

			Watch_Paths,
		}
	}

	/// Read the live indexing configuration and combine it with `Watch_Paths`.
	pub async fn From_Context(
		Context: &BackgroundIndexerContext,

		Watch_Paths: Vec<PathBuf>,
	) -> Self {
		let Config =
			Context.app_state.GetConfiguration().await.Indexing.clone();

		Self::From_Config(&Config, Watch_Paths)
	}
}

/// Lifecycle counters of one owner, read into an immutable `Snapshot`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counters {
	/// Operations admitted to `Operations` (one per watch/file/batch/scan
	/// job).
	pub Submitted: u64,

	/// Duplicate `IndexFile` requests coalesced onto a live flight.
	pub Coalesced: u64,

	/// Jobs settled with `Ok(Report)`.
	pub Completed: u64,

	/// Jobs settled with an error, `Failed` or `Degraded`.
	pub Failed: u64,

	/// Jobs settled `Cancelled` while still owned by the current generation.
	pub Cancelled: u64,

	/// Jobs settled `TimedOut`.
	pub Timed_Out: u64,

	/// Admissions refused because the in-flight bound was reached, the index
	/// is corrupted or the owner is shut down.
	pub Rejected: u64,

	/// Completions ignored because their operation key or generation was no
	/// longer live.
	pub Stale: u64,

	/// In-flight flights superseded by `Stop` or `Shutdown`.
	pub Invalidated: u64,

	/// Periodic ticks skipped because indexing is disabled, the index is
	/// corrupted, a scan is already in flight or every permit was taken.
	pub Skipped: u64,

	/// Files successfully indexed or confirmed across completed
	/// batch/file/scan jobs.
	pub Files_Indexed: u64,

	/// Per-file failures reported by completed batch/file/scan jobs.
	pub Files_Failed: u64,

	/// Coalesced path changes dropped because the pending map was full or the
	/// run stopped before they were admitted.
	pub Dropped_Changes: u64,

	/// Watcher observations dropped because the command mailbox was full.
	pub Dropped_Observations: u64,

	/// `Start` calls after the first.
	pub Restarts: u64,
}

/// Closed outcome vocabulary of one ledger record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Record_Kind {
	/// The job returned `Ok(Report)`.
	Completed,

	/// The job returned an error, `Failed` or `Degraded`.
	Failed,

	/// The job was cancelled before settlement while still owned.
	Cancelled,

	/// The job exceeded `Options::Timeout`.
	Timed_Out,

	/// A live flight was superseded by `Stop` or `Shutdown`.
	Invalidated,

	/// A completion arrived for an operation key or generation no longer live.
	Stale,
}

/// What kind of background indexing job an operation runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Job_Kind {
	/// Create and install the filesystem watcher.
	Watch,

	/// Index one file.
	File,

	/// Index a batch of changed paths.
	Batch,

	/// Re-scan the configured index directories.
	Scan,
}

/// One admitted job payload.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Job {
	/// Start the watcher over the given paths.
	Watch { Paths: Vec<PathBuf> },

	/// Index one file.
	File { Path: PathBuf },

	/// Index a batch of paths.
	Batch { Paths: Vec<PathBuf> },

	/// Re-scan the configured index directories.
	Scan,
}

impl Job {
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

/// One filesystem change observed by the watcher callback.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observation {
	/// The changed path.
	pub Path: PathBuf,

	/// The coalesced change kind for that path.
	pub Change: FileChangeType,
}

/// One bounded outcome-ledger row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
	/// Generational key of the settled operation.
	pub Op: RequestKey,

	/// Closed outcome kind.
	pub Kind: Record_Kind,

	/// Job kind, when known (`None` for a stale completion with no flight).
	pub Job: Option<Job_Kind>,

	/// Session generation the operation was admitted under (current generation
	/// for stale rows).
	pub Generation: u64,

	/// Files indexed or confirmed by the settled job.
	pub Files_Indexed: usize,

	/// Per-file failures reported by the settled job.
	pub Failures: usize,

	/// Error, cancellation, timeout, invalidation or stale message.
	pub Message: Option<String>,
}

/// Typed transition event emitted through the actor outbox.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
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

/// Immutable point-in-time view published through `Latest`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
	/// Current generation (advanced by every `Start`, `Stop` and `Shutdown`).
	pub Generation: u64,

	/// Whether a run generation is active (even when disabled by settings).
	pub Running: bool,

	/// Whether the owner reached its terminal shutdown.
	pub Closed: bool,

	/// Whether the effective settings enable watching and periodic scanning.
	pub Enabled: bool,

	/// Whether the watcher operation installed a live watcher.
	pub Watcher_Running: bool,

	/// Whether an owned periodic timer is armed.
	pub Periodic_Active: bool,

	/// Number of live flights.
	pub In_Flight: usize,

	/// Configured maximum number of live operations.
	pub Max_In_Flight: usize,

	/// Number of coalesced paths waiting in the pending change map.
	pub Pending_Changes: usize,

	/// Current value of the context's corruption flag.
	pub Is_Corrupted: bool,

	/// Effective settings captured from the last `Start`/`Reconfigure`.
	pub Settings: Index_Settings,

	/// Lifecycle counters.
	pub Counters: Counters,

	/// Retained ledger rows, oldest first.
	pub Ledger: Vec<Record>,

	/// Cumulative ledger evictions.
	pub Ledger_Dropped: u64,

	/// `Operations::metrics()` while the runtime is alive; `None` after
	/// shutdown.
	pub Runtime: Option<::Reactor::MetricsSnapshot>,
}

/// Reply to `Stop` and `Shutdown`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stop_Reply {
	/// Generation after the transition.
	pub Generation: u64,

	/// Flights superseded by the transition.
	pub Cancelled: usize,

	/// Whether a run generation was active before the transition.
	pub Was_Running: bool,
}

/// Typed commands accepted by the owner actor.
pub enum Command {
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

/// One watcher slot owned by the actor (or in transit inside a `Report`).
pub struct Watcher_Slot(std::sync::Mutex<Option<notify::RecommendedWatcher>>);

impl Watcher_Slot {
	/// Wrap one created watcher.
	fn New(Watcher: notify::RecommendedWatcher) -> Self {
		Self(std::sync::Mutex::new(Some(Watcher)))
	}

	/// Take and drop the stored watcher, ending its watch registrations.
	fn Close(&self) {
		let mut Guard =
			self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);

		let _ = Guard.take();
	}

	/// Whether the watcher is still stored.
	fn Is_Open(&self) -> bool {
		match self.0.lock() {
			Ok(Guard) => Guard.is_some(),

			Err(_) => false,
		}
	}
}

impl std::fmt::Debug for Watcher_Slot {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter
			.debug_struct("Watcher_Slot")
			.field("Is_Open", &self.Is_Open())
			.finish()
	}
}

/// Result of one admitted job (`T` of `Operations<Report, String>`).
#[derive(Clone)]
pub struct Report {
	/// Job kind that produced this report.
	pub Kind: Job_Kind,

	/// Generation the job was admitted under.
	pub Generation: u64,

	/// Files indexed or confirmed.
	pub Files_Indexed: usize,

	/// Files removed from the index (missing files in a batch).
	pub Files_Removed: usize,

	/// Per-file failures reported by the job.
	pub Failures: usize,

	/// Paths the watcher registered (watch jobs).
	pub Watched_Paths: usize,

	/// Paths the watcher skipped as missing or invalid (watch jobs).
	pub Skipped_Paths: usize,

	/// Live watcher produced by a watch job; installed by the owner only when
	/// the job's generation and paths are still current.
	pub Watcher: Option<Arc<Watcher_Slot>>,
}

impl Report {
	/// Empty report of `Kind` under `Generation`.
	fn Empty(Kind: Job_Kind, Generation: u64) -> Self {
		Self {
			Kind,

			Generation,

			Files_Indexed: 0,

			Files_Removed: 0,

			Failures: 0,

			Watched_Paths: 0,

			Skipped_Paths: 0,

			Watcher: None,
		}
	}
}

impl std::fmt::Debug for Report {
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

/// One in-flight job plus every caller coalesced onto it.
struct Flight {
	/// Generation the job was admitted under.
	Generation: u64,

	/// Job payload (path list, single path, watch paths or scan).
	Job: Job,

	/// Callers awaiting settlement.
	Waiters: Vec<oneshot::Sender<Result<Report, String>>>,
}

/// Timers owned by the actor and aborted on stop, shutdown or reschedule.
#[derive(Default)]
struct Timers {
	/// Debounce timer for the pending change map.
	Debounce: Option<tokio::task::JoinHandle<()>>,

	/// Periodic scan timer.
	Periodic: Option<tokio::task::JoinHandle<()>>,
}

type Actor_Slot = Arc<Mutex<Option<ReactorHandle<Command>>>>;

/// Lock the actor slot, recovering a poisoned guard instead of panicking.
fn Slot_Lock(
	Slot: &Mutex<Option<ReactorHandle<Command>>>,
) -> std::sync::MutexGuard<'_, Option<ReactorHandle<Command>>> {
	Slot.lock().unwrap_or_else(|Each| Each.into_inner())
}

/// Forwards `Operations` completions into the owner's bounded mailbox.
struct Forward;

impl ProactorTrait for Forward {
	type Completion = Completion<Report, String>;

	type Event = Completion<Report, String>;

	fn completed(
		&mut self,

		Item: Self::Completion,

		out: &mut Outbox<Self::Event>,
	) {
		out.push(Item);
	}
}

/// The single owner of background indexing state and jobs.
struct Owner {
	/// Normalized bounds and deadlines.
	Options: Options,

	/// Shared context supplying application state, the file index, the
	/// corruption flag and the indexing semaphore.
	Context: Arc<BackgroundIndexerContext>,

	/// Operation runtime while the owner is alive.
	Operations: Option<Operations<Report, String>>,

	/// Forwarding proactor task while the owner is alive.
	Forward_Task: Option<tokio::task::JoinHandle<()>>,

	/// Self-handle slot filled after `spawn`; timers clone from it and the
	/// watcher callback sends `Observe` through it.
	Actor_Slot: Actor_Slot,

	/// Observations refused by the watcher callback because the mailbox was
	/// full (read into the published counters).
	Observation_Overflow: Arc<AtomicU64>,

	/// Newest immutable snapshot cell.
	View: Latest<Arc<Snapshot>>,

	/// Live flights keyed by generational operation key.
	In_Flight: BBTreeMap<RequestKey, Flight>,

	/// Coalesced pending path changes owned by the shared debounce coalescer.
	Pending: Hosted::Debounce::Coalescer<PathBuf, FileChangeType>,

	/// Effective settings from the last `Start`/`Reconfigure`.
	Settings: Index_Settings,

	/// Current run generation.
	Generation: u64,

	/// Number of `Start` calls handled so far.
	Starts: u64,

	/// Whether a run generation is active.
	Running: bool,

	/// Whether the owner reached its terminal shutdown.
	Closed: bool,

	/// Installed watcher, when running.
	Watcher: Option<Arc<Watcher_Slot>>,

	/// Whether the installed watcher is live.
	Watcher_Running: bool,

	/// Owned debounce and periodic timers.
	Timers: Timers,

	/// Bounded outcome ledger.
	Ledger: Ring<Record>,

	/// Lifecycle counters.
	Counters: Counters,
}

impl Owner {
	/// Clone the actor's self-handle, when the runner has started.
	fn Actor(&self) -> Option<ReactorHandle<Command>> {
		Slot_Lock(&self.Actor_Slot).clone()
	}

	/// Read the context's corruption flag.
	fn Is_Corrupted(&self) -> bool {
		self.Context.corruption_detected.load(Ordering::Acquire)
	}

	/// Counters with the watcher callback's overflow counter folded in.
	fn Snapshot_Counters(&self) -> Counters {
		let mut Counters = self.Counters;

		Counters.Dropped_Observations =
			self.Observation_Overflow.load(Ordering::Relaxed);

		Counters
	}

	/// Publish a fresh immutable view after every state transition.
	fn Publish(&self) {
		let Snapshot = Snapshot {
			Generation: self.Generation,

			Running: self.Running,

			Closed: self.Closed,

			Enabled: self.Settings.Enabled,

			Watcher_Running: self.Watcher_Running,

			Periodic_Active: self.Timers.Periodic.is_some(),

			In_Flight: self.In_Flight.len(),

			Max_In_Flight: self.Options.Max_In_Flight,

			Pending_Changes: self.Pending.Pending(),

			Is_Corrupted: self.Is_Corrupted(),

			Settings: self.Settings.clone(),

			Counters: self.Snapshot_Counters(),

			Ledger: self.Ledger.iter().cloned().collect(),

			Ledger_Dropped: self.Ledger.dropped(),

			Runtime: self.Operations.as_ref().map(|Each| Each.metrics()),
		};

		self.View.publish(Arc::new(Snapshot));
	}

	/// Append one row to the bounded outcome ledger.
	fn Record(&mut self, Row: Record) { let _ = self.Ledger.push(Row); }

	/// Abort both owned timers.
	fn Abort_Timers(&mut self) {
		if let Some(Task) = self.Timers.Debounce.take() {
			Task.abort();
		}

		if let Some(Task) = self.Timers.Periodic.take() {
			Task.abort();
		}
	}

	/// Arm (or re-arm) the single debounce timer for the current generation.
	fn Schedule_Debounce(&mut self, Delay: Duration) {
		if let Some(Task) = self.Timers.Debounce.take() {
			Task.abort();
		}

		if !self.Running || self.Closed {
			return;
		}

		let Some(Actor) = self.Actor() else {
			return;
		};

		let Generation = self.Generation;

		let Ok(Task) = Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
				tokio::time::sleep(Delay).await;

				let _ = Actor.send(Command::Debounce_Tick { Generation }).await;
			},
		) else {
			return;
		};

		self.Timers.Debounce = Some(Task);
	}

	/// Arm (or re-arm) the single periodic scan timer for the current
	/// generation.
	fn Schedule_Periodic(&mut self, Delay: Duration) {
		if let Some(Task) = self.Timers.Periodic.take() {
			Task.abort();
		}

		if !self.Running || self.Closed {
			return;
		}

		let Some(Actor) = self.Actor() else {
			return;
		};

		let Generation = self.Generation;

		let Ok(Task) = Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
				tokio::time::sleep(Delay).await;

				let _ = Actor.send(Command::Periodic_Tick { Generation }).await;
			},
		) else {
			return;
		};

		self.Timers.Periodic = Some(Task);
	}

	/// Take and drop the installed watcher, if any.
	fn Close_Watcher(&mut self) {
		if let Some(Slot) = self.Watcher.take() {
			Slot.Close();
		}

		self.Watcher_Running = false;
	}

	/// Refuse one admission: count, publish, record the event and reply to
	/// every waiter with the same message.
	fn Refuse(
		&mut self,

		Kind: Job_Kind,

		Message: String,

		Waiters: Vec<oneshot::Sender<Result<Report, String>>>,

		out: &mut Outbox<Event>,
	) -> String {
		self.Counters.Rejected += 1;

		out.push(Event::Rejected { Job: Kind, Generation: self.Generation });

		self.Publish();

		for Waiter in Waiters {
			let _ = Waiter.send(Err(Message.clone()));
		}

		Message
	}

	/// Admit one job without waiting for a permit, or refuse it.
	fn Admit(
		&mut self,

		Job: Job,

		Waiters: Vec<oneshot::Sender<Result<Report, String>>>,

		out: &mut Outbox<Event>,
	) -> Result<RequestKey, String> {
		let Kind = Job.Kind();

		if self.Closed {
			return Err(self.Refuse(
				Kind,
				String::from("background indexer is shut down"),
				Waiters,
				out,
			));
		}

		let Some(Operations) = self.Operations.clone() else {
			return Err(self.Refuse(
				Kind,
				String::from("background indexer is shut down"),
				Waiters,
				out,
			));
		};

		let Context = self.Context.clone();

		let Slot = self.Actor_Slot.clone();

		let Overflow = self.Observation_Overflow.clone();

		let Generation = self.Generation;

		let Task_Job = Job.clone();

		let Handle = match Operations.try_submit_timeout(
			async move {
				Run_Job(Context, Task_Job, Slot, Overflow, Generation).await
			},
			self.Options.Timeout,
		) {
			Ok(Handle) => Handle,

			Err(SubmitError::Overloaded(_)) => {
				let Message = format!(
					"background indexer is at capacity ({} in flight); retry \
					 later",
					self.Options.Max_In_Flight
				);

				return Err(self.Refuse(Kind, Message, Waiters, out));
			},

			Err(SubmitError::Closed(_)) => {
				return Err(self.Refuse(
					Kind,
					String::from("background indexer is shut down"),
					Waiters,
					out,
				));
			},
		};

		let Op = Handle.key();

		// The owner tracks settlement by RequestKey; detaching keeps the
		// operation running for the proactor without an armed caller handle.
		Handle.detach();

		self.In_Flight
			.insert(Op, Flight { Generation: self.Generation, Job, Waiters });

		self.Counters.Submitted += 1;

		out.push(Event::Started_Job {
			Op,
			Job: Kind,
			Generation: self.Generation,
		});

		self.Publish();

		Ok(Op)
	}

	/// Record a completion that no live flight (or no live generation) owns.
	fn Stale_Completion(&mut self, Op: RequestKey, out: &mut Outbox<Event>) {
		self.Counters.Stale += 1;

		self.Record(Record {
			Op,
			Kind: Record_Kind::Stale,
			Job: None,
			Generation: self.Generation,
			Files_Indexed: 0,
			Failures: 0,
			Message: Some(String::from(
				"completion for a stale or unknown operation",
			)),
		});

		out.push(Event::Stale { Op });

		self.Publish();
	}

	/// Settle one admitted job: counters, watcher installation, ledger, event,
	/// waiters, published snapshot, then retry pending debounced work.
	fn Settle(
		&mut self,

		Op: RequestKey,

		Flight: Flight,

		Outcome: Operation_Outcome<Report, String>,

		out: &mut Outbox<Event>,
	) {
		let Generation = Flight.Generation;

		let Job_Kind = Flight.Job.Kind();

		let (Kind, Reply) = match Outcome {
			Operation_Outcome::Completed(Value) => {
				(Record_Kind::Completed, Ok(Value))
			},

			Operation_Outcome::Failed(Message)
			| Operation_Outcome::Degraded(Message) => {
				(Record_Kind::Failed, Err(Message))
			},

			Operation_Outcome::Cancelled => {
				(
					Record_Kind::Cancelled,
					Err(String::from("background indexing job was cancelled")),
				)
			},

			Operation_Outcome::TimedOut => {
				(
					Record_Kind::Timed_Out,
					Err(format!(
						"background indexing job exceeded the {:?} deadline",
						self.Options.Timeout
					)),
				)
			},
		};

		match Kind {
			Record_Kind::Completed => self.Counters.Completed += 1,

			Record_Kind::Failed => self.Counters.Failed += 1,

			Record_Kind::Cancelled => self.Counters.Cancelled += 1,

			Record_Kind::Timed_Out => self.Counters.Timed_Out += 1,

			_ => {},
		}

		let (Files_Indexed, Failures) = match &Reply {
			Ok(Value) => (Value.Files_Indexed, Value.Failures),

			Err(_) => (0, 0),
		};

		if Kind == Record_Kind::Completed {
			self.Counters.Files_Indexed += Files_Indexed as u64;

			self.Counters.Files_Failed += Failures as u64;
		}

		if let Ok(Value) = &Reply {
			if Value.Kind == Job_Kind::Watch {
				let Current = Generation == self.Generation
					&& self.Running
					&& self.Settings.Enabled
					&& matches!(
						&Flight.Job,

						Job::Watch { Paths }
							if Paths == &self.Settings.Watch_Paths
					);

				if Current {
					self.Close_Watcher();

					if let Some(Watcher) = &Value.Watcher {
						self.Watcher = Some(Watcher.clone());

						self.Watcher_Running = true;
					}
				}

				// A watcher from a superseded generation or stale paths is
				// never installed and closes when `Reply` drops below.
			}
		}

		let Message = Reply.as_ref().err().cloned();

		self.Record(Record {
			Op,
			Kind,
			Job: Some(Job_Kind),
			Generation,
			Files_Indexed,
			Failures,
			Message: Message.clone(),
		});

		out.push(Event::Settled {
			Op,
			Kind,
			Job: Job_Kind,
			Generation,
			Files_Indexed,
			Failures,
			Message,
		});

		for Waiter in Flight.Waiters {
			let _ = Waiter.send(Reply.clone());
		}

		self.Publish();

		// Completion-driven draining: a freed permit immediately retries aged
		// pending changes.
		let _ = self.Flush_Pending(false, out);

		self.Arm_Debounce_If_Needed();
	}

	/// Admit aged (or, when `Force`, all) pending changes as one batch. Returns
	/// whether a batch was admitted; a capacity refusal re-submits every ready
	/// entry so it is kept for a later retry.
	fn Flush_Pending(&mut self, Force: bool, out: &mut Outbox<Event>) -> bool {
		if !self.Running
			|| self.Closed
			|| !self.Settings.Enabled
			|| self.Is_Corrupted()
		{
			return false;
		}

		let Ready: Vec<(PathBuf, FileChangeType)> = if Force {
			self.Pending.Flush()
		} else {
			let Generation = self.Pending.Generation();

			match self.Pending.Tick(Generation) {
				Hosted::Debounce::Tick_Outcome::Ready { Entries } => Entries,

				_ => Vec::new(),
			}
		};

		if Ready.is_empty() {
			return false;
		}

		let Paths: Vec<PathBuf> =
			Ready.iter().map(|(Path, _)| Path.clone()).collect();

		if self.Admit(Job::Batch { Paths }, Vec::new(), out).is_err() {
			let Now = self.Pending.Uptime();

			let Aged_At = if Force {
				Now
			} else {
				Now.checked_sub(self.Options.Debounce).unwrap_or(Now)
			};

			for (Path, Change) in Ready {
				let _ = self.Pending.Submit_At(Path, Change, Aged_At);
			}

			return false;
		}

		self.Publish();

		true
	}

	/// Recreate the shared pending coalescer with the current bounds, dropping
	/// every pending path.
	fn Reset_Pending(&mut self) {
		let Clock = self.Pending.Clock();

		self.Pending = Hosted::Debounce::Coalescer::With_Clock(
			Hosted::Debounce::Options::New(
				self.Options.Debounce,
				self.Options.Max_Pending,
			),
			Clock,
		);
	}

	/// Cancel every live flight in `Operations`, reply to its waiters and
	/// record it as invalidated. Returns how many flights were superseded.
	fn Supersede(&mut self, Reason: &str) -> usize {
		let Flights: Vec<(RequestKey, Flight)> =
			std::mem::take(&mut self.In_Flight).into_iter().collect();

		let Count = Flights.len();

		for (Op, Flight) in Flights {
			self.Counters.Invalidated += 1;

			self.Record(Record {
				Op,
				Kind: Record_Kind::Invalidated,
				Job: Some(Flight.Job.Kind()),
				Generation: Flight.Generation,
				Files_Indexed: 0,
				Failures: 0,
				Message: Some(Reason.to_string()),
			});

			for Waiter in Flight.Waiters {
				let _ = Waiter.send(Err(Reason.to_string()));
			}

			if let Some(Operations) = self.Operations.clone() {
				let _ = Hosted::Execution::Spawn::Owned(
					Hosted::Execution::Lane::ExecutionLane::Background,
					async move {
						let _ = Operations.cancel(Op).await;
					},
				);
			}
		}

		Count
	}

	/// Handle `Command::Start`: begin a new run generation.
	fn Start(
		&mut self,

		Settings: Index_Settings,

		Reply: oneshot::Sender<Result<u64, String>>,

		out: &mut Outbox<Event>,
	) {
		if self.Closed {
			let _ = Reply
				.send(Err(String::from("background indexer is shut down")));

			return;
		}

		if self.Running {
			let _ = Reply.send(Err(String::from(
				"background indexing is already running",
			)));

			return;
		}

		if self.Starts > 0 {
			self.Counters.Restarts += 1;
		}

		self.Starts += 1;

		self.Generation += 1;

		self.Settings = Settings;

		self.Running = true;

		self.Reset_Pending();

		self.Abort_Timers();

		if self.Settings.Enabled {
			let _ = self.Admit(
				Job::Watch { Paths: self.Settings.Watch_Paths.clone() },
				Vec::new(),
				out,
			);

			self.Schedule_Periodic(Duration::ZERO);
		}

		out.push(Event::Started {
			Generation: self.Generation,
			Enabled: self.Settings.Enabled,
		});

		self.Publish();

		let _ = Reply.send(Ok(self.Generation));
	}

	/// Handle `Command::Stop`: end the active run generation.
	fn Stop(
		&mut self,

		Reply: oneshot::Sender<Stop_Reply>,

		out: &mut Outbox<Event>,
	) {
		if self.Closed {
			let _ = Reply.send(Stop_Reply {
				Generation: self.Generation,
				Cancelled: 0,
				Was_Running: false,
			});

			return;
		}

		let Was_Running = self.Running;

		self.Running = false;

		self.Generation += 1;

		self.Abort_Timers();

		self.Close_Watcher();

		let Dropped = self.Pending.Pending() as u64;

		self.Reset_Pending();

		self.Counters.Dropped_Changes += Dropped;

		let Cancelled = self.Supersede("background indexing stopped");

		out.push(Event::Stopped { Generation: self.Generation, Cancelled });

		self.Publish();

		let _ = Reply.send(Stop_Reply {
			Generation: self.Generation,
			Cancelled,
			Was_Running,
		});
	}

	/// Handle `Command::Reconfigure`: replace settings without advancing the
	/// generation.
	fn Reconfigure(
		&mut self,

		Settings: Index_Settings,

		Reply: oneshot::Sender<Result<Index_Settings, String>>,

		out: &mut Outbox<Event>,
	) {
		if self.Closed {
			let _ = Reply
				.send(Err(String::from("background indexer is shut down")));

			return;
		}

		let Previous = self.Settings.clone();

		self.Settings = Settings;

		if self.Running {
			let Paths_Changed =
				Previous.Watch_Paths != self.Settings.Watch_Paths;

			if self.Settings.Enabled {
				if Previous.Update_Interval != self.Settings.Update_Interval
					|| Previous.Enabled != self.Settings.Enabled
				{
					self.Schedule_Periodic(self.Settings.Update_Interval);
				}

				let Watch_In_Flight = self
					.In_Flight
					.values()
					.any(|Flight| matches!(&Flight.Job, Job::Watch { .. }));

				if Paths_Changed || (!self.Watcher_Running && !Watch_In_Flight)
				{
					if Paths_Changed {
						self.Close_Watcher();
					}

					let _ = self.Admit(
						Job::Watch { Paths: self.Settings.Watch_Paths.clone() },
						Vec::new(),
						out,
					);
				}
			} else {
				if let Some(Task) = self.Timers.Periodic.take() {
					Task.abort();
				}

				if let Some(Task) = self.Timers.Debounce.take() {
					Task.abort();
				}

				let Dropped = self.Pending.Pending() as u64;

				self.Reset_Pending();

				self.Counters.Dropped_Changes += Dropped;

				self.Close_Watcher();
			}
		}

		out.push(Event::Reconfigured {
			Generation: self.Generation,
			Enabled: self.Settings.Enabled,
		});

		self.Publish();

		let _ = Reply.send(Ok(self.Settings.clone()));
	}

	/// Handle `Command::IndexFile`: admit, coalesce onto a live flight for the
	/// same path, or refuse.
	fn Index_File(
		&mut self,

		Path: PathBuf,

		Reply: oneshot::Sender<Result<Report, String>>,

		out: &mut Outbox<Event>,
	) {
		if self.Closed {
			let _ = self.Refuse(
				Job_Kind::File,
				String::from("background indexer is shut down"),
				vec![Reply],
				out,
			);

			return;
		}

		if self.Is_Corrupted() {
			let _ = self.Refuse(
				Job_Kind::File,
				String::from("index is marked corrupted"),
				vec![Reply],
				out,
			);

			return;
		}

		let Existing = self.In_Flight.iter().find_map(|(Op, Flight)| {
			match &Flight.Job {
				Job::File { Path: Existing } if Existing == &Path => Some(*Op),

				_ => None,
			}
		});

		if let Some(Op) = Existing {
			if let Some(Flight) = self.In_Flight.get_mut(&Op) {
				Flight.Waiters.push(Reply);
			}

			self.Counters.Coalesced += 1;

			out.push(Event::Coalesced { Op, Job: Job_Kind::File });

			self.Publish();

			return;
		}

		let _ = self.Admit(Job::File { Path }, vec![Reply], out);
	}

	/// Handle `Command::IndexBatch`: admit or refuse one explicit batch.
	fn Index_Batch(
		&mut self,

		Paths: Vec<PathBuf>,

		Reply: oneshot::Sender<Result<Report, String>>,

		out: &mut Outbox<Event>,
	) {
		if self.Closed {
			let _ = self.Refuse(
				Job_Kind::Batch,
				String::from("background indexer is shut down"),
				vec![Reply],
				out,
			);

			return;
		}

		if self.Is_Corrupted() {
			let _ = self.Refuse(
				Job_Kind::Batch,
				String::from("index is marked corrupted"),
				vec![Reply],
				out,
			);

			return;
		}

		let _ = self.Admit(Job::Batch { Paths }, vec![Reply], out);
	}

	/// Handle `Command::Drain`: flush every pending change now and await the
	/// batch report through the caller's waiter.
	fn Drain(
		&mut self,

		Reply: oneshot::Sender<Result<Report, String>>,

		out: &mut Outbox<Event>,
	) {
		if self.Closed {
			let _ = Reply
				.send(Err(String::from("background indexer is shut down")));

			return;
		}

		if self.Is_Corrupted() {
			let _ = self.Refuse(
				Job_Kind::Batch,
				String::from("index is marked corrupted"),
				vec![Reply],
				out,
			);

			return;
		}

		let Ready_Entries: Vec<(PathBuf, FileChangeType)> =
			self.Pending.Flush();

		let Ready: Vec<PathBuf> =
			Ready_Entries.iter().map(|(Path, _)| Path.clone()).collect();

		if Ready.is_empty() {
			let _ =
				Reply.send(Ok(Report::Empty(Job_Kind::Batch, self.Generation)));

			return;
		}

		match self.Admit(Job::Batch { Paths: Ready.clone() }, vec![Reply], out)
		{
			Ok(_) => {
				self.Publish();
			},

			// The refusal already replied; pending entries stay for a later
			// flush.
			Err(_) => {
				let Now = self.Pending.Uptime();

				for (Path, Change) in Ready_Entries {
					let _ = self.Pending.Submit_At(Path, Change, Now);
				}
			},
		}
	}

	/// Handle `Command::Completed`: settle the live flight or reject a stale
	/// completion without applying it.
	fn Completed(
		&mut self,

		Op: RequestKey,

		Outcome: Operation_Outcome<Report, String>,

		out: &mut Outbox<Event>,
	) {
		let Some(Flight) = self.In_Flight.remove(&Op) else {
			self.Stale_Completion(Op, out);

			return;
		};

		if Flight.Generation != self.Generation {
			for Waiter in Flight.Waiters {
				let _ = Waiter.send(Err(String::from(
					"background indexing job was superseded",
				)));
			}

			self.Stale_Completion(Op, out);

			return;
		}

		self.Settle(Op, Flight, Outcome, out);
	}

	/// Handle `Command::Observe`: coalesce watcher changes into the bounded
	/// pending map and arm the debounce timer.
	fn Observe(&mut self, Changes: Vec<Observation>) {
		if !self.Running
			|| self.Closed
			|| !self.Settings.Enabled
			|| self.Is_Corrupted()
		{
			return;
		}

		let mut Accepted = false;

		for Observation { Path, Change } in Changes {
			let Merged = self
				.Pending
				.Get(&Path)
				.map_or(Change, |Existing| Existing.max(Change));

			match self.Pending.Submit(Path, Merged) {
				Hosted::Debounce::Submit_Outcome::Accepted
				| Hosted::Debounce::Submit_Outcome::Coalesced => {
					Accepted = true;
				},

				Hosted::Debounce::Submit_Outcome::Full => {
					self.Counters.Dropped_Changes += 1;
				},

				Hosted::Debounce::Submit_Outcome::Closed => {},
			}
		}

		if Accepted {
			self.Arm_Debounce_If_Needed();

			self.Publish();
		}
	}

	/// Arm the single debounce timer when none is armed and no pending entry is
	/// already aged. An already-aged entry is waiting for a permit and is
	/// retried by the next job completion (`Settle`), never by a spin timer.
	fn Arm_Debounce_If_Needed(&mut self) {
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

	/// Handle `Command::Debounce_Tick`: flush aged changes, then re-arm for the
	/// earliest remaining cutoff when needed.
	fn Debounce_Tick(&mut self, Generation: u64, out: &mut Outbox<Event>) {
		if self.Closed
			|| !self.Running
			|| !self.Settings.Enabled
			|| Generation != self.Generation
			|| self.Is_Corrupted()
		{
			return;
		}

		// The firing timer task is finishing; release its handle before
		// deciding whether a new timer is needed.
		self.Timers.Debounce = None;

		let _ = self.Flush_Pending(false, out);

		self.Arm_Debounce_If_Needed();
	}

	/// Handle `Command::Periodic_Tick`: admit one full scan when enabled,
	/// uncorrupted and idle, then arm the next interval.
	fn Periodic_Tick(&mut self, Generation: u64, out: &mut Outbox<Event>) {
		if self.Closed || !self.Running || Generation != self.Generation {
			return;
		}

		// The firing timer task is finishing; release its handle.
		self.Timers.Periodic = None;

		if !self.Settings.Enabled {
			return;
		}

		if self.Is_Corrupted() {
			self.Counters.Skipped += 1;
		} else if self
			.In_Flight
			.values()
			.any(|Flight| matches!(&Flight.Job, Job::Scan))
		{
			self.Counters.Skipped += 1;
		} else if self.Admit(Job::Scan, Vec::new(), out).is_err() {
			self.Counters.Skipped += 1;
		}

		self.Schedule_Periodic(self.Settings.Update_Interval);

		self.Publish();
	}

	/// Handle `Command::Shutdown`: terminal graceful transition.
	fn Shutdown(
		&mut self,

		Reply: Option<oneshot::Sender<Stop_Reply>>,

		out: &mut Outbox<Event>,
	) {
		if self.Closed {
			if let Some(Reply) = Reply {
				let _ = Reply.send(Stop_Reply {
					Generation: self.Generation,
					Cancelled: 0,
					Was_Running: false,
				});
			}

			return;
		}

		let Was_Running = self.Running;

		self.Closed = true;

		self.Running = false;

		self.Generation += 1;

		self.Abort_Timers();

		self.Close_Watcher();

		let Dropped = self.Pending.Pending() as u64;

		self.Reset_Pending();

		self.Counters.Dropped_Changes += Dropped;

		let Cancelled = self.Supersede("background indexer is shutting down");

		// Drop the runtime handle and the forwarding proactor so the
		// completion mailbox closes and the forward task ends.
		self.Operations.take();

		if let Some(Task) = self.Forward_Task.take() {
			Task.abort();
		}

		// Release the stored self-handle clone so the runner ends once every
		// external handle is gone.
		let Own = Slot_Lock(&self.Actor_Slot).take();

		drop(Own);

		out.push(Event::Shutdown { Generation: self.Generation, Cancelled });

		self.Publish();

		if let Some(Reply) = Reply {
			let _ = Reply.send(Stop_Reply {
				Generation: self.Generation,
				Cancelled,
				Was_Running,
			});
		}
	}
}

impl ReactorTrait for Owner {
	type Command = Command;

	type Event = Event;

	fn handle(&mut self, Message: Command, out: &mut Outbox<Event>) {
		match Message {
			Command::Start { Settings, Reply } => {
				self.Start(Settings, Reply, out);
			},

			Command::Stop { Reply } => {
				self.Stop(Reply, out);
			},

			Command::Reconfigure { Settings, Reply } => {
				self.Reconfigure(Settings, Reply, out);
			},

			Command::IndexFile { Path, Reply } => {
				self.Index_File(Path, Reply, out);
			},

			Command::IndexBatch { Paths, Reply } => {
				self.Index_Batch(Paths, Reply, out);
			},

			Command::Drain { Reply } => {
				self.Drain(Reply, out);
			},

			Command::Shutdown { Reply } => {
				self.Shutdown(Reply, out);
			},

			Command::Completed(Completion { key: Op, outcome: Outcome }) => {
				self.Completed(Op, Outcome, out);
			},

			Command::Observe { Changes } => {
				self.Observe(Changes);
			},

			Command::Debounce_Tick { Generation } => {
				self.Debounce_Tick(Generation, out);
			},

			Command::Periodic_Tick { Generation } => {
				self.Periodic_Tick(Generation, out);
			},
		}
	}
}

/// Cheap cloneable handle to one running background indexing owner.
#[derive(Clone)]
pub struct Handle {
	Inner: Arc<Handle_Inner>,
}

struct Handle_Inner {
	Actor: ReactorHandle<Command>,

	View: Latest<Arc<Snapshot>>,
}

impl Drop for Handle_Inner {
	fn drop(&mut self) {
		if self.Actor.is_closed() {
			return;
		}

		if Hosted::Execution::Runtime::Available() {
			let Actor = self.Actor.clone();

			let _ = Hosted::Execution::Spawn::Owned(
				Hosted::Execution::Lane::ExecutionLane::Background,
				async move {
					let _ = Actor.send(Command::Shutdown { Reply: None }).await;
				},
			);
		} else {
			let _ = self.Actor.try_send(Command::Shutdown { Reply: None });
		}
	}
}

impl Handle {
	/// The newest published snapshot (lock-free, never awaits).
	pub fn Snapshot(&self) -> Snapshot { (**self.Inner.View.borrow()).clone() }

	/// Subscribe to the newest published snapshots (coalescing watch).
	pub fn Subscribe(&self) -> tokio::sync::watch::Receiver<Arc<Snapshot>> {
		self.Inner.View.subscribe()
	}

	/// Whether the command port refuses new requests.
	pub fn is_closed(&self) -> bool { self.Inner.Actor.is_closed() }

	/// Start a new run generation with the given settings.
	///
	/// # Errors
	///
	/// Returns a closed-owner, duplicate-start or dropped-reply message.
	pub async fn Start(&self, Settings: Index_Settings) -> Result<u64, String> {
		let (Reply, Response) = oneshot::channel();

		self.Inner
			.Actor
			.send(Command::Start { Settings, Reply })
			.await
			.map_err(|_| String::from("background indexer is closed"))?;

		Response.await.map_err(|_| {
			String::from("background indexer dropped the request")
		})?
	}

	/// Stop the active run generation.
	///
	/// # Errors
	///
	/// Returns a closed-owner or dropped-reply message.
	pub async fn Stop(&self) -> Result<Stop_Reply, String> {
		let (Reply, Response) = oneshot::channel();

		self.Inner
			.Actor
			.send(Command::Stop { Reply })
			.await
			.map_err(|_| String::from("background indexer is closed"))?;

		Response
			.await
			.map_err(|_| String::from("background indexer dropped the request"))
	}

	/// Replace settings without advancing the generation.
	///
	/// # Errors
	///
	/// Returns a closed-owner or dropped-reply message.
	pub async fn Reconfigure(
		&self,

		Settings: Index_Settings,
	) -> Result<Index_Settings, String> {
		let (Reply, Response) = oneshot::channel();

		self.Inner
			.Actor
			.send(Command::Reconfigure { Settings, Reply })
			.await
			.map_err(|_| String::from("background indexer is closed"))?;

		Response.await.map_err(|_| {
			String::from("background indexer dropped the request")
		})?
	}

	/// Index one file and await its report.
	///
	/// # Errors
	///
	/// Returns a capacity, corruption, shutdown, cancellation, timeout or
	/// worker message.
	pub async fn IndexFile(
		&self,

		Path: impl Into<PathBuf>,
	) -> Result<Report, String> {
		let (Reply, Response) = oneshot::channel();

		self.Inner
			.Actor
			.send(Command::IndexFile { Path: Path.into(), Reply })
			.await
			.map_err(|_| String::from("background indexer is closed"))?;

		Response.await.map_err(|_| {
			String::from("background indexer dropped the request")
		})?
	}

	/// Index a batch of paths and await its report.
	///
	/// # Errors
	///
	/// Returns a capacity, corruption, shutdown, cancellation, timeout or
	/// worker message.
	pub async fn IndexBatch(
		&self,

		Paths: Vec<PathBuf>,
	) -> Result<Report, String> {
		let (Reply, Response) = oneshot::channel();

		self.Inner
			.Actor
			.send(Command::IndexBatch { Paths, Reply })
			.await
			.map_err(|_| String::from("background indexer is closed"))?;

		Response.await.map_err(|_| {
			String::from("background indexer dropped the request")
		})?
	}

	/// Flush every pending debounced change as one batch and await its report.
	///
	/// # Errors
	///
	/// Returns a capacity, corruption, shutdown, cancellation, timeout or
	/// worker message.
	pub async fn Drain(&self) -> Result<Report, String> {
		let (Reply, Response) = oneshot::channel();

		self.Inner
			.Actor
			.send(Command::Drain { Reply })
			.await
			.map_err(|_| String::from("background indexer is closed"))?;

		Response.await.map_err(|_| {
			String::from("background indexer dropped the request")
		})?
	}

	/// Gracefully shut the owner down and await its reply.
	///
	/// # Errors
	///
	/// Returns a closed-owner or dropped-reply message.
	pub async fn Shutdown(&self) -> Result<Stop_Reply, String> {
		let (Reply, Response) = oneshot::channel();

		self.Inner
			.Actor
			.send(Command::Shutdown { Reply: Some(Reply) })
			.await
			.map_err(|_| String::from("background indexer is closed"))?;

		Response
			.await
			.map_err(|_| String::from("background indexer dropped the request"))
	}
}

/// Spawn one background indexing owner on the current Tokio runtime.
///
/// `Sink` receives typed transition events in outbox order.
pub fn Start(
	Options: Options,

	Context: Arc<BackgroundIndexerContext>,

	Sink: impl FnMut(Event) + Send + 'static,
) -> Handle {
	let Options = Options.Normalized();

	let View: Latest<Arc<Snapshot>> = Latest::new(Arc::new(Snapshot {
		Generation: 0,

		Running: false,

		Closed: false,

		Enabled: false,

		Watcher_Running: false,

		Periodic_Active: false,

		In_Flight: 0,

		Max_In_Flight: Options.Max_In_Flight,

		Pending_Changes: 0,

		Is_Corrupted: false,

		Settings: Index_Settings::default(),

		Counters: Counters::default(),

		Ledger: Vec::new(),

		Ledger_Dropped: 0,

		Runtime: None,
	}));

	let Slot: Actor_Slot = Arc::new(Mutex::new(None));

	let Slot_For_Sink = Arc::clone(&Slot);

	let (Operations, Forward_Task) =
		spawn_operations::<Report, String, Forward, _>(
			Forward,
			Options.Completion_Capacity,
			Options.Max_In_Flight,
			move |Item| {
				let Some(Actor) = Slot_Lock(&Slot_For_Sink).clone() else {
					return;
				};

				let Retry = Actor.clone();

				match Actor.try_send(Command::Completed(Item)) {
					Ok(()) => {},

					Err(tokio::sync::mpsc::error::TrySendError::Full(
						Pending,
					)) => {
						// At most `Max_In_Flight` completions can need this
						// bounded fallback: each admitted operation settles
						// exactly once.
						let _ = Hosted::Execution::Spawn::Owned(
							Hosted::Execution::Lane::ExecutionLane::Background,
							async move {
								let _ = Retry.send(Pending).await;
							},
						);
					},

					Err(tokio::sync::mpsc::error::TrySendError::Closed(_)) => {
					},
				}
			},
		);

	let (Actor, _Runner) = spawn(
		Owner {
			Options: Options.clone(),

			Context,

			Operations: Some(Operations),

			Forward_Task: Some(Forward_Task),

			Actor_Slot: Arc::clone(&Slot),

			Observation_Overflow: Arc::new(AtomicU64::new(0)),

			View: View.clone(),

			In_Flight: BBTreeMap::new(),

			Pending: Hosted::Debounce::Coalescer::New(
				Hosted::Debounce::Options::New(
					Options.Debounce,
					Options.Max_Pending,
				),
			),

			Settings: Index_Settings::default(),

			Generation: 0,

			Starts: 0,

			Running: false,

			Closed: false,

			Watcher: None,

			Watcher_Running: false,

			Timers: Timers::default(),

			Ledger: Ring::new(Options.Ledger),

			Counters: Counters::default(),
		},
		Options.Capacity,
		Sink,
	);

	*Slot_Lock(&Slot) = Some(Actor.clone());

	Handle { Inner: Arc::new(Handle_Inner { Actor, View }) }
}

/// Run one job to its typed result on the operation task.
async fn Run_Job(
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

/// Create the recursive watcher over the existing valid paths and return it
/// inside the report for the owner to install.
async fn Watch_Paths(
	Context: Arc<BackgroundIndexerContext>,

	Paths: Vec<PathBuf>,

	Slot: Actor_Slot,

	Overflow: Arc<AtomicU64>,

	Generation: u64,
) -> Result<Report, String> {
	use notify::Watcher;

	let Corruption = Context.corruption_detected.clone();

	let Slot_For_Callback = Arc::clone(&Slot);

	let mut Watcher = notify::RecommendedWatcher::new(
		move |Result: std::result::Result<notify::Event, notify::Error>| {
			let Ok(Event) = Result else {
				return;
			};

			if Corruption.load(Ordering::Acquire) {
				return;
			}

			let Some(Change) = Watch::EventKindToChangeType(Event.kind) else {
				return;
			};

			let Patterns = Watch::GetDefaultIgnoredPatterns();

			let mut Changes = Vec::new();

			for Path in &Event.paths {
				if Watch::ShouldWatchPath(Path, &Patterns) {
					Changes.push(Observation { Path: Path.clone(), Change });
				}
			}

			if Changes.is_empty() {
				return;
			}

			let Some(Actor) = Slot_Lock(&Slot_For_Callback).clone() else {
				return;
			};

			match Actor.try_send(Command::Observe { Changes }) {
				Ok(()) => {},

				Err(tokio::sync::mpsc::error::TrySendError::Full(Pending)) => {
					if let Command::Observe { Changes } = Pending {
						Overflow
							.fetch_add(Changes.len() as u64, Ordering::Relaxed);
					}
				},

				Err(tokio::sync::mpsc::error::TrySendError::Closed(_)) => {},
			}
		},
		notify::Config::default(),
	)
	.map_err(|Error| format!("failed to create file watcher: {Error}"))?;

	let mut Watched = 0usize;

	let mut Skipped = 0usize;

	for Path in &Paths {
		if !Path.exists() {
			Skipped += 1;

			continue;
		}

		match Watch::ValidateWatchPath(Path) {
			Ok(()) => {
				Watcher.watch(Path, notify::RecursiveMode::Recursive).map_err(
					|Error| {
						format!(
							"failed to watch path {}: {Error}",
							Path.display()
						)
					},
				)?;

				Watched += 1;
			},

			Err(Error) => {
				dev_log!(
					"indexing",
					"warn: [StartWatcher] Skipping invalid watch path {}: {}",
					Path.display(),
					Error
				);

				Skipped += 1;
			},
		}
	}

	let mut Report = Report::Empty(Job_Kind::Watch, Generation);

	Report.Watched_Paths = Watched;

	Report.Skipped_Paths = Skipped;

	Report.Watcher = Some(Arc::new(Watcher_Slot::New(Watcher)));

	dev_log!(
		"indexing",
		"[StartWatcher] File watcher started successfully for {} paths",
		Paths.len()
	);

	Ok(Report)
}

/// Index (or remove) one file in the shared file index.
async fn Index_One(
	Context: &BackgroundIndexerContext,

	Path: PathBuf,

	Generation: u64,
) -> Result<Report, String> {
	let Config = Context.app_state.GetConfiguration().await.Indexing.clone();

	let mut Index = Context.file_index.write().await;

	match crate::Indexing::Store::UpdateIndex::Update::UpdateSingleFile::Fn(
		&mut Index, &Path, &Config,
	)
	.await
	{
		Ok(Some(_Metadata)) => {
			let mut Report = Report::Empty(Job_Kind::File, Generation);

			Report.Files_Indexed = 1;

			Ok(Report)
		},

		Ok(None) => {
			let mut Report = Report::Empty(Job_Kind::File, Generation);

			Report.Files_Removed = 1;

			Ok(Report)
		},

		Err(Error) => {
			Err(format!("failed to index {}: {Error}", Path.display()))
		},
	}
}

/// Apply one batch of paths to the shared file index.
async fn Index_Many(
	Context: &BackgroundIndexerContext,

	Paths: Vec<PathBuf>,

	Generation: u64,
) -> Result<Report, String> {
	if Paths.is_empty() {
		return Ok(Report::Empty(Job_Kind::Batch, Generation));
	}

	let Config = Context.app_state.GetConfiguration().await.Indexing.clone();

	let mut Index = Context.file_index.write().await;

	match crate::Indexing::Store::UpdateIndex::Update::UpdateFilesBatch::Fn(
		&mut Index, Paths, &Config,
	)
	.await
	{
		Ok(Result) => {
			let mut Report = Report::Empty(Job_Kind::Batch, Generation);

			Report.Files_Indexed = Result.Body.updated_count as usize;

			Report.Files_Removed = Result.Body.removed_count as usize;

			Report.Failures = Result.Body.error_count as usize;

			Ok(Report)
		},

		Err(Error) => Err(format!("failed to update index batch: {Error}")),
	}
}

/// Run the existing full directory indexer against the configured index
/// directory and persist the index.
async fn Scan_Configured(
	Context: &BackgroundIndexerContext,

	Generation: u64,
) -> Result<Report, String> {
	let Config = Context.app_state.GetConfiguration().await.Indexing.clone();

	let Directory = Config.IndexDirectory.clone();

	let Index_Directory =
		crate::Configuration::ConfigurationManager::ConfigurationConfigurationManager::ExpandPath(
			&Directory,
		)
		.map_err(|Error| {
			format!("failed to expand index directory `{Directory}`: {Error}")
		})?;

	crate::Indexing::Store::StoreEntry::Save::EnsureIndexDirectory::Fn(
		&Index_Directory,
	)
	.await
	.map_err(|Error| {
		format!(
			"failed to prepare index directory {}: {Error}",
			Index_Directory.display()
		)
	})?;

	let Indexer =
		crate::Indexing::FileIndexer::FileIndexer::FileIndexerFileIndexer {
			AppState: Context.app_state.clone(),

			file_index: Context.file_index.clone(),

			index_directory: Index_Directory,

			file_watcher: Context.file_watcher.clone(),

			indexing_semaphore: Context.indexing_semaphore.clone(),

			corruption_detected: Context.corruption_detected.clone(),
		};

	match Indexer.IndexDirectory(Directory, Vec::new(), Vec::new(), 0).await {
		Ok(Result) => {
			let mut Report = Report::Empty(Job_Kind::Scan, Generation);

			Report.Files_Indexed = Result.Body.files_indexed as usize;

			Report.Failures = Result.Body.files_with_errors as usize;

			Ok(Report)
		},

		Err(Error) => Err(format!("background index scan failed: {Error}")),
	}
}

/// Start (or restart) background indexing through the owner stored on the
/// context. Returns legacy-shaped handles: `Ok((None, None))` because the
/// stored `Handle` owns the task lifetimes.
pub async fn StartAll(
	Context: Arc<BackgroundIndexerContext>,

	Watch_Paths: Vec<PathBuf>,
) -> crate::Result<(
	Option<tokio::task::JoinHandle<()>>,
	Option<tokio::task::JoinHandle<()>>,
)> {
	let Settings = Index_Settings::From_Context(&Context, Watch_Paths).await;

	let Handle = {
		let mut Slot = Context.reactor.lock().await;

		let Existing = match &*Slot {
			Some(Existing)
				if !Existing.is_closed() && !Existing.Snapshot().Closed =>
			{
				Some(Existing.clone())
			},

			_ => None,
		};

		match Existing {
			Some(Existing) => Existing,

			None => {
				let Started =
					Start(Options::default(), Context.clone(), |_| {});

				*Slot = Some(Started.clone());

				Started
			},
		}
	};

	match Handle.Start(Settings).await {
		Ok(Generation) => {
			dev_log!(
				"indexing",
				"[StartWatcher] Background indexing reactor started \
				 (generation {})",
				Generation
			);
		},

		Err(Error) => {
			dev_log!(
				"indexing",
				"warn: [StartWatcher] Background indexing reactor refused \
				 start: {}",
				Error
			);
		},
	}

	Ok((None, None))
}

/// Stop background indexing through the owner stored on the context. Returns
/// whether an owner handle existed (and was asked to stop).
pub async fn StopAll(Context: &BackgroundIndexerContext) -> bool {
	let Some(Handle) = Context.reactor.lock().await.clone() else {
		return false;
	};

	if Handle.is_closed() || Handle.Snapshot().Closed {
		return true;
	}

	match Handle.Stop().await {
		Ok(Reply) => {
			dev_log!(
				"indexing",
				"[StartWatcher] Background indexing reactor stopped \
				 (generation {}, cancelled {})",
				Reply.Generation,
				Reply.Cancelled
			);
		},

		Err(Error) => {
			dev_log!(
				"indexing",
				"warn: [StartWatcher] Background indexing reactor stop failed: \
				 {}",
				Error
			);
		},
	}

	true
}

#[cfg(test)]
mod Tests {
	use bbtree::unsync::BBTreeMap;

	use super::*;

	/// Test options with generous deadlines and a short debounce.
	fn test_options() -> Options {
		Options {
			Capacity: 8,

			Completion_Capacity: 8,

			Max_In_Flight: 2,

			Timeout: Duration::from_secs(10),

			Ledger: 16,

			Debounce: Duration::from_millis(20),

			Max_Pending: 16,
		}
	}

	/// Build an application configuration whose indexing section points at a
	/// temp index directory and accepts `.rs` files.
	fn test_config(
		Root: &std::path::Path,

		Enabled: bool,
	) -> crate::Configuration::AirConfiguration::ConfigurationAirConfiguration
	{
		let mut Config =
			crate::Configuration::AirConfiguration::ConfigurationAirConfiguration::default();

		Config.Indexing.Enabled = Enabled;

		Config.Indexing.IndexDirectory =
			Root.join("index").to_string_lossy().to_string();

		Config.Indexing.UpdateIntervalMinutes = 1;

		Config.Indexing.FileTypes = vec!["*.rs".to_string()];

		Config.Indexing.MaxParallelIndexing = 2;

		Config.Indexing.MaxFileSizeMb = 10;

		Config
	}

	/// Build a real `BackgroundIndexerContext` over an empty in-memory index.
	async fn test_context(
		Root: &std::path::Path,

		Enabled: bool,
	) -> Arc<BackgroundIndexerContext> {
		Arc::new(BackgroundIndexerContext::new(
			Arc::new(
				App_State::New(Arc::new(test_config(Root, Enabled)))
					.await
					.expect("build application state"),
			),
			Arc::new(tokio::sync::RwLock::new(
				FileIndexBody {
					files: BBTreeMap::new(),

					content_index: BBTreeMap::new(),

					symbol_index: BBTreeMap::new(),

					file_symbols: BBTreeMap::new(),

					last_updated: chrono::Utc::now(),

					index_version: String::from("test"),

					index_checksum: String::new(),
				}
				.Into_Row(),
			)),
		))
	}

	/// Poll `Condition` until it holds or the test deadline expires.
	async fn wait_until<F>(Condition: F)
	where
		F: Fn() -> bool, {
		tokio::time::timeout(Duration::from_secs(10), async {
			loop {
				if Condition() {
					break;
				}

				tokio::time::sleep(Duration::from_millis(5)).await;
			}
		})
		.await
		.expect("condition was not reached before the test deadline");
	}

	/// Start, duplicate-start refusal, stop, restart with a new generation and
	/// graceful shutdown.
	#[tokio::test]
	async fn start_stop_restart_cycles_generations() {
		let Dir = tempfile::tempdir().expect("create temp dir");

		let Context = test_context(Dir.path(), true).await;

		let Handle = Start(test_options(), Context.clone(), |_| {});

		let Settings = Index_Settings::From_Context(
			&Context,
			vec![Dir.path().to_path_buf()],
		)
		.await;

		assert_eq!(
			Handle.Start(Settings.clone()).await.expect("first start"),
			1
		);

		let Duplicate = Handle
			.Start(Settings.clone())
			.await
			.expect_err("duplicate start must be refused");

		assert!(Duplicate.contains("already running"), "{Duplicate}");

		wait_until(|| Handle.Snapshot().Watcher_Running).await;

		let First = Handle.Snapshot();

		assert!(First.Running);

		assert_eq!(First.Generation, 1);

		assert!(First.Enabled);

		assert!(First.Counters.Submitted >= 1);

		let Stopped = Handle.Stop().await.expect("stop");

		assert_eq!(Stopped.Generation, 2);

		assert!(Stopped.Was_Running);

		let After_Stop = Handle.Snapshot();

		assert!(!After_Stop.Running);

		assert!(!After_Stop.Watcher_Running);

		assert_eq!(After_Stop.Generation, 2);

		assert_eq!(After_Stop.In_Flight, 0);

		assert_eq!(Handle.Start(Settings).await.expect("restart"), 3);

		wait_until(|| Handle.Snapshot().Watcher_Running).await;

		let Restarted = Handle.Snapshot();

		assert!(Restarted.Running);

		assert_eq!(Restarted.Generation, 3);

		assert!(Restarted.Counters.Restarts >= 1);

		let Closed = Handle.Shutdown().await.expect("shutdown");

		assert!(Closed.Generation >= 4);

		let After = Handle.Snapshot();

		assert!(After.Closed);

		assert!(!After.Running);

		assert!(!After.Watcher_Running);

		assert!(
			Handle
				.IndexFile(Dir.path().join("after-shutdown.rs"))
				.await
				.is_err()
		);
	}

	/// Explicit single-file and batch jobs update the shared index and record
	/// completed ledger rows and counters.
	#[tokio::test]
	async fn index_file_and_batch_update_index_and_record_ledger() {
		let Dir = tempfile::tempdir().expect("create temp dir");

		let A = Dir.path().join("a.rs");

		let B = Dir.path().join("b.rs");

		std::fs::write(&A, "fn alpha() {}").expect("write a.rs");

		std::fs::write(&B, "fn beta() {}").expect("write b.rs");

		let Context = test_context(Dir.path(), false).await;

		let Handle = Start(test_options(), Context.clone(), |_| {});

		let Settings = Index_Settings::From_Context(&Context, Vec::new()).await;

		assert_eq!(Handle.Start(Settings).await.expect("start"), 1);

		let Single =
			Handle.IndexFile(A.clone()).await.expect("index single file");

		assert_eq!(Single.Kind, Job_Kind::File);

		assert_eq!(Single.Files_Indexed, 1);

		assert_eq!(Single.Generation, 1);

		assert!(Context.file_index.read().await.Body.files.contains_key(&A));

		let Batch = Handle
			.IndexBatch(vec![A.clone(), B.clone()])
			.await
			.expect("index batch");

		assert_eq!(Batch.Kind, Job_Kind::Batch);

		assert_eq!(Batch.Files_Indexed, 2);

		assert!(Context.file_index.read().await.Body.files.contains_key(&B));

		let View = Handle.Snapshot();

		assert_eq!(View.Counters.Submitted, 2);

		assert_eq!(View.Counters.Completed, 2);

		assert_eq!(View.Counters.Files_Indexed, 3);

		assert_eq!(View.In_Flight, 0);

		assert!(View.Ledger.iter().any(|Row| {
			Row.Kind == Record_Kind::Completed
				&& Row.Job == Some(Job_Kind::File)
		}));

		assert!(View.Ledger.iter().any(|Row| {
			Row.Kind == Record_Kind::Completed
				&& Row.Job == Some(Job_Kind::Batch)
		}));
	}

	/// Two queued `IndexFile` commands for the same path in one actor batch
	/// coalesce onto a single admitted operation.
	#[tokio::test]
	async fn queued_duplicate_file_requests_coalesce() {
		let Dir = tempfile::tempdir().expect("create temp dir");

		let A = Dir.path().join("a.rs");

		std::fs::write(&A, "fn alpha() {}").expect("write a.rs");

		let Context = test_context(Dir.path(), false).await;

		let Handle = Start(test_options(), Context.clone(), |_| {});

		let Settings = Index_Settings::From_Context(&Context, Vec::new()).await;

		assert_eq!(Handle.Start(Settings).await.expect("start"), 1);

		let (First_Tx, First_Rx) = oneshot::channel();

		let (Second_Tx, Second_Rx) = oneshot::channel();

		Handle
			.Inner
			.Actor
			.try_send(Command::IndexFile { Path: A.clone(), Reply: First_Tx })
			.expect("enqueue first");

		Handle
			.Inner
			.Actor
			.try_send(Command::IndexFile { Path: A.clone(), Reply: Second_Tx })
			.expect("enqueue second");

		let First = First_Rx.await.expect("first reply").expect("first ok");

		let Second = Second_Rx.await.expect("second reply").expect("second ok");

		assert_eq!(First.Files_Indexed, 1);

		assert_eq!(Second.Files_Indexed, 1);

		let View = Handle.Snapshot();

		assert_eq!(View.Counters.Submitted, 1);

		assert_eq!(View.Counters.Coalesced, 1);

		assert_eq!(View.Counters.Completed, 1);
	}

	/// A `Stop` in the same batch as `Start` supersedes the in-flight watch
	/// job; its late completion is rejected as stale and never installs a
	/// watcher.
	#[tokio::test]
	async fn stop_cancels_in_flight_and_late_completion_is_stale() {
		let Dir = tempfile::tempdir().expect("create temp dir");

		let Context = test_context(Dir.path(), true).await;

		let Handle = Start(test_options(), Context.clone(), |_| {});

		let Settings = Index_Settings::From_Context(
			&Context,
			vec![Dir.path().to_path_buf()],
		)
		.await;

		let (Start_Tx, Start_Rx) = oneshot::channel();

		let (Stop_Tx, Stop_Rx) = oneshot::channel();

		Handle
			.Inner
			.Actor
			.try_send(Command::Start { Settings, Reply: Start_Tx })
			.expect("enqueue start");

		Handle
			.Inner
			.Actor
			.try_send(Command::Stop { Reply: Stop_Tx })
			.expect("enqueue stop");

		assert_eq!(Start_Rx.await.expect("start reply").expect("start ok"), 1);

		let Stopped = Stop_Rx.await.expect("stop reply");

		assert_eq!(Stopped.Generation, 2);

		assert!(Stopped.Was_Running);

		assert_eq!(Stopped.Cancelled, 1);

		wait_until(|| Handle.Snapshot().Counters.Stale >= 1).await;

		let View = Handle.Snapshot();

		assert!(!View.Running);

		assert_eq!(View.Generation, 2);

		assert_eq!(View.In_Flight, 0);

		assert_eq!(View.Counters.Submitted, 1);

		assert_eq!(View.Counters.Invalidated, 1);

		assert_eq!(View.Counters.Stale, 1);

		assert_eq!(View.Counters.Completed, 0);

		assert!(!View.Watcher_Running);

		assert!(
			View.Ledger.iter().any(|Row| Row.Kind == Record_Kind::Invalidated)
		);

		assert!(View.Ledger.iter().any(|Row| Row.Kind == Record_Kind::Stale));
	}

	/// `Start`/`Stop`/`Start` queued in one batch: the first generation's late
	/// completion is stale, the third generation's watcher is installed.
	#[tokio::test]
	async fn restart_rejects_late_completion_from_previous_generation() {
		let Dir = tempfile::tempdir().expect("create temp dir");

		let Context = test_context(Dir.path(), true).await;

		let Handle = Start(test_options(), Context.clone(), |_| {});

		let Settings = Index_Settings::From_Context(
			&Context,
			vec![Dir.path().to_path_buf()],
		)
		.await;

		let (First_Tx, First_Rx) = oneshot::channel();

		let (Stop_Tx, Stop_Rx) = oneshot::channel();

		let (Second_Tx, Second_Rx) = oneshot::channel();

		Handle
			.Inner
			.Actor
			.try_send(Command::Start {
				Settings: Settings.clone(),
				Reply: First_Tx,
			})
			.expect("enqueue first start");

		Handle
			.Inner
			.Actor
			.try_send(Command::Stop { Reply: Stop_Tx })
			.expect("enqueue stop");

		Handle
			.Inner
			.Actor
			.try_send(Command::Start { Settings, Reply: Second_Tx })
			.expect("enqueue second start");

		assert_eq!(
			First_Rx.await.expect("first start reply").expect("first start ok"),
			1
		);

		let Stopped = Stop_Rx.await.expect("stop reply");

		assert_eq!(Stopped.Generation, 2);

		assert_eq!(Stopped.Cancelled, 1);

		assert_eq!(
			Second_Rx
				.await
				.expect("second start reply")
				.expect("second start ok"),
			3
		);

		wait_until(|| {
			let View = Handle.Snapshot();

			View.Watcher_Running && View.Counters.Stale >= 1
		})
		.await;

		let View = Handle.Snapshot();

		assert!(View.Running);

		assert_eq!(View.Generation, 3);

		assert_eq!(View.In_Flight, 0);

		assert!(View.Counters.Submitted >= 2);

		assert_eq!(View.Counters.Invalidated, 1);

		assert_eq!(View.Counters.Stale, 1);

		assert!(View.Counters.Completed >= 1);

		assert!(View.Watcher_Running);

		assert_eq!(View.Counters.Restarts, 1);

		assert!(View.Ledger.iter().any(|Row| Row.Kind == Record_Kind::Stale));
	}

	/// One permit admits the first queued request and refuses the excess with
	/// `at capacity`; the ledger keeps only its newest row.
	#[tokio::test]
	async fn bounds_reject_excess_admissions_and_bound_the_ledger() {
		let Dir = tempfile::tempdir().expect("create temp dir");

		let A = Dir.path().join("a.rs");

		let B = Dir.path().join("b.rs");

		let C = Dir.path().join("c.rs");

		std::fs::write(&A, "fn alpha() {}").expect("write a.rs");

		std::fs::write(&B, "fn beta() {}").expect("write b.rs");

		std::fs::write(&C, "fn gamma() {}").expect("write c.rs");

		let Context = test_context(Dir.path(), false).await;

		let Handle = Start(
			Options {
				Capacity: 4,

				Completion_Capacity: 4,

				Max_In_Flight: 1,

				Timeout: Duration::from_secs(10),

				Ledger: 1,

				Debounce: Duration::from_millis(20),

				Max_Pending: 2,
			},
			Context.clone(),
			|_| {},
		);

		let Settings = Index_Settings::From_Context(&Context, Vec::new()).await;

		assert_eq!(Handle.Start(Settings).await.expect("start"), 1);

		let (One_Tx, One_Rx) = oneshot::channel();

		let (Two_Tx, Two_Rx) = oneshot::channel();

		let (Three_Tx, Three_Rx) = oneshot::channel();

		Handle
			.Inner
			.Actor
			.try_send(Command::IndexFile { Path: A.clone(), Reply: One_Tx })
			.expect("enqueue one");

		Handle
			.Inner
			.Actor
			.try_send(Command::IndexFile { Path: B.clone(), Reply: Two_Tx })
			.expect("enqueue two");

		Handle
			.Inner
			.Actor
			.try_send(Command::IndexFile { Path: C.clone(), Reply: Three_Tx })
			.expect("enqueue three");

		One_Rx.await.expect("one reply").expect("first request admitted");

		let Two = Two_Rx
			.await
			.expect("two reply")
			.expect_err("second request must be refused at capacity");

		let Three = Three_Rx
			.await
			.expect("three reply")
			.expect_err("third request must be refused at capacity");

		assert!(Two.contains("at capacity"), "{Two}");

		assert!(Three.contains("at capacity"), "{Three}");

		let After_Burst = Handle.Snapshot();

		assert_eq!(After_Burst.Counters.Submitted, 1);

		assert_eq!(After_Burst.Counters.Rejected, 2);

		wait_until(|| Handle.Snapshot().Counters.Completed >= 1).await;

		assert_eq!(
			Handle
				.IndexFile(B.clone())
				.await
				.expect("second request")
				.Files_Indexed,
			1
		);

		let View = Handle.Snapshot();

		assert_eq!(View.Counters.Submitted, 2);

		assert_eq!(View.Counters.Completed, 2);

		assert_eq!(View.Counters.Rejected, 2);

		assert_eq!(View.Max_In_Flight, 1);

		assert_eq!(View.Ledger.len(), 1);

		assert!(View.Ledger_Dropped >= 1);

		assert_eq!(View.Ledger[0].Kind, Record_Kind::Completed);
	}

	/// The pending change map is bounded per path; `Drain` flushes it
	/// immediately regardless of the debounce cutoff and awaits the report.
	#[tokio::test]
	async fn pending_changes_are_bounded_and_drain_flushes() {
		let Dir = tempfile::tempdir().expect("create temp dir");

		let One = Dir.path().join("one.rs");

		let Two = Dir.path().join("two.rs");

		let Three = Dir.path().join("three.rs");

		std::fs::write(&One, "fn one() {}").expect("write one.rs");

		std::fs::write(&Two, "fn two() {}").expect("write two.rs");

		let Context = test_context(Dir.path(), false).await;

		let Handle = Start(
			Options {
				Capacity: 8,

				Completion_Capacity: 8,

				Max_In_Flight: 2,

				Timeout: Duration::from_secs(10),

				Ledger: 8,

				Debounce: Duration::from_secs(60),

				Max_Pending: 2,
			},
			Context.clone(),
			|_| {},
		);

		let Settings = Index_Settings::From_Context(&Context, Vec::new()).await;

		assert_eq!(Handle.Start(Settings).await.expect("start"), 1);

		for Path in [One.clone(), Two.clone(), Three.clone()] {
			Handle
				.Inner
				.Actor
				.send(Command::Observe {
					Changes: vec![Observation {
						Path,

						Change: FileChangeType::Created,
					}],
				})
				.await
				.expect("enqueue observation");
		}

		// An observation for an already-pending path updates it in place and
		// never consumes a new slot.
		Handle
			.Inner
			.Actor
			.send(Command::Observe {
				Changes: vec![Observation {
					Path: One.clone(),

					Change: FileChangeType::Modified,
				}],
			})
			.await
			.expect("enqueue update");

		wait_until(|| Handle.Snapshot().Pending_Changes == 2).await;

		let Pending = Handle.Snapshot();

		assert_eq!(Pending.Pending_Changes, 2);

		assert_eq!(Pending.Counters.Dropped_Changes, 1);

		let Drained = Handle.Drain().await.expect("drain pending changes");

		assert_eq!(Drained.Kind, Job_Kind::Batch);

		assert_eq!(Drained.Files_Indexed, 2);

		assert_eq!(Drained.Files_Removed, 0);

		assert_eq!(Drained.Failures, 0);

		let After = Handle.Snapshot();

		assert_eq!(After.Pending_Changes, 0);

		assert_eq!(After.Counters.Files_Indexed, 2);

		assert_eq!(After.Counters.Completed, 1);

		assert!(Context.file_index.read().await.Body.files.contains_key(&One));

		assert!(Context.file_index.read().await.Body.files.contains_key(&Two));

		// Draining an empty pending map replies with an empty batch report.
		let Empty = Handle.Drain().await.expect("drain empty");

		assert_eq!(Empty.Kind, Job_Kind::Batch);

		assert_eq!(Empty.Files_Indexed, 0);
	}

	/// A zero total deadline settles `TimedOut`, replies with the deadline
	/// message and never touches the index.
	#[tokio::test]
	async fn timeout_settles_timed_out_and_ledger_records_it() {
		let Dir = tempfile::tempdir().expect("create temp dir");

		let A = Dir.path().join("a.rs");

		std::fs::write(&A, "fn alpha() {}").expect("write a.rs");

		let Context = test_context(Dir.path(), false).await;

		let Handle = Start(
			Options {
				Capacity: 8,

				Completion_Capacity: 8,

				Max_In_Flight: 2,

				Timeout: Duration::ZERO,

				Ledger: 8,

				Debounce: Duration::from_millis(20),

				Max_Pending: 16,
			},
			Context.clone(),
			|_| {},
		);

		let Settings = Index_Settings::From_Context(&Context, Vec::new()).await;

		assert_eq!(Handle.Start(Settings).await.expect("start"), 1);

		let Refused = Handle
			.IndexFile(A.clone())
			.await
			.expect_err("zero deadline must time out");

		assert!(Refused.contains("deadline"), "{Refused}");

		wait_until(|| Handle.Snapshot().Counters.Timed_Out >= 1).await;

		let View = Handle.Snapshot();

		assert_eq!(View.Counters.Timed_Out, 1);

		assert_eq!(View.Counters.Completed, 0);

		assert_eq!(View.In_Flight, 0);

		assert!(
			View.Ledger.iter().any(|Row| Row.Kind == Record_Kind::Timed_Out)
		);

		assert!(!Context.file_index.read().await.Body.files.contains_key(&A));
	}

	/// `Reconfigure` swaps settings and watcher/periodic activity without
	/// advancing the generation.
	#[tokio::test]
	async fn reconfigure_updates_settings_without_advancing_generation() {
		let Dir = tempfile::tempdir().expect("create temp dir");

		let Context = test_context(Dir.path(), false).await;

		let Handle = Start(test_options(), Context.clone(), |_| {});

		let Settings = Index_Settings::From_Context(&Context, Vec::new()).await;

		assert_eq!(Handle.Start(Settings.clone()).await.expect("start"), 1);

		assert!(!Handle.Snapshot().Watcher_Running);

		let Enabled_Settings = Index_Settings::From_Context(
			&Context,
			vec![Dir.path().to_path_buf()],
		)
		.await;

		assert!(
			Handle
				.Reconfigure(Enabled_Settings.clone())
				.await
				.expect("reconfigure on")
				.Enabled
		);

		wait_until(|| Handle.Snapshot().Watcher_Running).await;

		let View = Handle.Snapshot();

		assert_eq!(View.Generation, 1);

		assert!(View.Enabled);

		assert_eq!(View.Settings.Watch_Paths, Enabled_Settings.Watch_Paths);

		assert!(
			!Handle
				.Reconfigure(Settings.clone())
				.await
				.expect("reconfigure off")
				.Enabled
		);

		wait_until(|| !Handle.Snapshot().Watcher_Running).await;

		let View = Handle.Snapshot();

		assert_eq!(View.Generation, 1);

		assert!(!View.Enabled);

		assert!(!View.Watcher_Running);
	}

	/// Every bound is clamped into its documented range.
	#[test]
	fn options_clamp_bounds() {
		let Normalized = Options {
			Capacity: 0,

			Completion_Capacity: 0,

			Max_In_Flight: 0,

			Timeout: Duration::from_secs(1),

			Ledger: usize::MAX,

			Debounce: Duration::from_millis(1),

			Max_Pending: 0,
		}
		.Normalized();

		assert_eq!(Normalized.Capacity, 1);

		assert_eq!(Normalized.Completion_Capacity, 1);

		assert_eq!(Normalized.Max_In_Flight, 1);

		assert_eq!(Normalized.Ledger, 1024);

		assert_eq!(Normalized.Max_Pending, 1);
	}

	/// The runtime gate is off without an explicit truthy environment value,
	/// so base profiles and feature-only test runs keep the legacy path.
	#[test]
	fn requested_follows_truthy_environment_gate() {
		assert!(!Requested_From(None));

		assert!(!Requested_From(Some("")));

		assert!(!Requested_From(Some("0")));

		assert!(!Requested_From(Some("false")));

		assert!(Requested_From(Some("1")));

		assert!(Requested_From(Some("true")));
	}
}

use bbtree::unsync::BBTreeMap;
