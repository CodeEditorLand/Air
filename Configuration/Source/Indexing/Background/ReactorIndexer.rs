//! # LibraryAir::Indexing::Background::ReactorIndexer: opt-in single-owner background indexing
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
//! - `Entry::Start::Fn(<View::Options::Struct>, <Context>, <Sink>) ->
//!   Handle::Struct` spawns one `Session::Owner::Struct` actor (the single
//!   owner of background indexing state and jobs) on the current Tokio runtime
//!   and returns its cheap cloneable `Handle::Struct`. The actor owns: the run
//!   generation, the running/closed flags, the effective settings, the watcher
//!   slot, the debounce timer, the periodic-scan timer, the pending
//!   debounced-change map, every in-flight job keyed by its generational
//!   `RequestKey`, a bounded outcome ledger and lifecycle counters. Workers
//!   mutate the shared `FileIndexRow` behind its existing `RwLock`; no other
//!   component writes it on the gated path.
//! - `Handle::Struct::Start(<View::Index_Settings::Struct>) -> Result<u64,
//!   String>` starts a run generation: it refuses a duplicate start, increments
//!   `Generation`, admits the watcher operation when `Indexing.Enabled` is
//!   true, schedules the periodic scan timer and replies with the new
//!   generation.
//! - `Handle::Struct::Stop() -> Result<Session::Stop_Reply::Struct, String>`
//!   stops the run: increments `Generation` (so every timer and late completion
//!   from the stopped run is stale), aborts both owned timers, closes the
//!   watcher, clears pending changes, cancels every in-flight operation through
//!   `Operations::cancel` and replies with `{ Generation, Cancelled,
//!   Was_Running }`.
//! - `Handle::Struct::Reconfigure(<View::Index_Settings::Struct>) ->
//!   Result<View::Index_Settings::Struct, String>` replaces the settings
//!   without advancing the generation: it reschedules the periodic timer,
//!   restarts the watcher when `Watch_Paths` changed or no watcher is running,
//!   and closes the watcher and periodic timer when indexing is disabled.
//! - `Handle::Struct::IndexFile(<Path>) -> Result<Outcome::Report::Struct,
//!   String>` indexes one file; duplicate in-flight requests for the same path
//!   coalesce onto the live flight (counted `Coalesced`).
//!   `Handle::Struct::IndexBatch(<Paths>)` indexes a batch.
//!   `Handle::Struct::Drain()` flushes every pending debounced change as one
//!   batch and awaits its report. `Handle::Struct::Shutdown()` performs the
//!   graceful terminal transition and awaits its reply; dropping the last
//!   `Handle::Struct` sends the same shutdown best-effort.
//! - Every job is admitted through `Reactor::Operations::try_submit_timeout`
//!   with the generational `RequestKey` and a total deadline
//!   (`View::Options::Struct::Timeout`); at most
//!   `View::Options::Struct::Max_In_Flight` jobs hold a permit. Admission
//!   refuses immediately when full (`Rejected`) or shut down; a job never waits
//!   inside the actor.
//! - Completions route through a forwarding `Session::Forward::Struct` proactor
//!   into the same bounded actor mailbox; the owner removes the flight by
//!   `RequestKey` and rejects a completion whose flight is missing or whose
//!   generation is no longer current (`Stale`, recorded in the ledger, never
//!   applied).
//! - Debounced work is completion-driven: the watcher callback only `try_send`s
//!   typed `Protocol::Command::Enum::Observe` commands (mailbox overflow is
//!   counted in `Dropped_Observations`), the owner coalesces changes per path
//!   through the shared `Hosted::Debounce::Coalescer` (bounded by
//!   `View::Options::Struct::Max_Pending`; overflow counted in
//!   `Dropped_Changes`) and arms one owned debounce timer; when it fires the
//!   aged changes are admitted as one `Batch`, and each job completion retries
//!   the flush so aged work is admitted as soon as a permit frees.
//! - Observation: `Handle::Struct::Snapshot()` returns the newest immutable
//!   `Arc<View::Snapshot::Struct>` published through `Reactor::Latest` after
//!   every state transition (generation, flags, in-flight count, pending count,
//!   counters, bounded ledger and `Operations::metrics()`);
//!   `Handle::Struct::Subscribe()` yields a coalescing watch receiver of
//!   snapshots. Typed `Protocol::Event::Enum` values are emitted to the sink in
//!   outbox order per command batch.
//! - `Entry::StartAll::Fn`/`Entry::StopAll::Fn`/`GetWatcherStatus` route
//!   through the handle when the feature is on and `LAND_REACTOR_INDEXING` is
//!   truthy (or, for stop/status, when a handle is already stored on the
//!   context); `Entry::StartAll::Fn` returns `Ok((None, None))` on the gated
//!   path because the handle owns the task lifetimes and `Entry::StopAll::Fn`
//!   awaits the stop reply.
//!
//! ## Limits
//!
//! - The owner must be started inside a Tokio runtime context;
//!   `Entry::Start::Fn` panics otherwise, matching `Reactor::Actor::spawn`.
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
//!
//! ## Hierarchy
//!
//! - `Vocabulary`: `Record_Kind` and `Job_Kind`, each a nameless closed enum.
//! - `Outcome`: `Report` (with its `Empty` and `ImplDebug` leaves) and the
//!   bounded ledger row `Record`.
//! - `View`: `Options` (`Default`, `Normalized`), `Index_Settings` (`Default`,
//!   `From_Config`, `From_Context`), `Counters` and `Snapshot`.
//! - `Protocol`: typed `Command` and `Event` enums plus the `Observation`
//!   payload.
//! - `Session`: `Job` (`Kind`), `Flight`, `Timers`, `Stop_Reply`,
//!   `Watcher_Slot` (`New`, `Close`, `Is_Open`, `ImplDebug`), `Forward`
//!   (`ImplProactor`), `Actor_Slot`, `Slot_Lock` and the single-owner `Owner`
//!   state machine with its `View`, `Timer`, `Admission`, `Pending`, `Command`,
//!   `Tick`, `Completion`, `Close_Watcher` and `ImplReactor` children.
//! - `Worker`: `Run_Job`, `Watch_Paths`, `Index_One`, `Index_Many` and
//!   `Scan_Configured`, the job bodies executed on the `Operations` task.
//! - `Handle`: the public cloneable handle (`Struct`) with its `Inner`
//!   (`ImplDrop`), `Snapshot`, `Subscribe`, `IsClosed`, `Start`, `Stop`,
//!   `Reconfigure`, `IndexFile`, `IndexBatch`, `Drain` and `Shutdown` leaves.
//! - `Entry`: `Gate_Env`, `Requested`, `Requested_From`, `Start`, `StartAll`
//!   and `StopAll`.
//! - `Test`: one leaf per unit test plus its `Support` helpers.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "ReactorIndexer/Vocabulary.rs"]
pub mod Vocabulary;

#[path = "ReactorIndexer/Outcome.rs"]
pub mod Outcome;

#[path = "ReactorIndexer/View.rs"]
pub mod View;

#[path = "ReactorIndexer/Protocol.rs"]
pub mod Protocol;

#[path = "ReactorIndexer/Session.rs"]
pub mod Session;

#[path = "ReactorIndexer/Worker.rs"]
pub mod Worker;

#[path = "ReactorIndexer/Handle.rs"]
pub mod Handle;

#[path = "ReactorIndexer/Entry.rs"]
pub mod Entry;

#[cfg(test)]
#[path = "ReactorIndexer/Test.rs"]
mod Test;
