//! # LibraryAir::Indexing::Background::ReactorIndexer::Test: ReactorIndexer unit tests
//!
//! ## Contract
//!
//! - One leaf per test; `Support` holds the options, configuration, context
//!   and polling helpers shared by the lifecycle, request, bounds and gate
//!   tests.
//! - Proves: start/stop/restart generation cycles; explicit single-file and
//!   batch jobs update the shared index and record ledger rows; queued
//!   duplicate requests coalesce; stop cancels in-flight work and late
//!   completions are stale; restart rejects previous-generation completions;
//!   bounds reject excess admissions and bound the ledger; pending changes are
//!   bounded and `Drain` flushes; a zero deadline settles `Timed_Out`;
//!   `Reconfigure` updates settings without advancing the generation; bounds
//!   clamp into their documented ranges; the runtime gate follows truthy
//!   environment values.
//!
//! ## Limits
//!
//! - Tests use only temporary directories under the system temp directory and
//!   remove them when they finish.

#[path = "Test/Support.rs"]
mod Support;

#[path = "Test/StartStopRestartCyclesGenerations.rs"]
mod StartStopRestartCyclesGenerations;

#[path = "Test/IndexFileAndBatchUpdateIndexAndRecordLedger.rs"]
mod IndexFileAndBatchUpdateIndexAndRecordLedger;

#[path = "Test/QueuedDuplicateFileRequestsCoalesce.rs"]
mod QueuedDuplicateFileRequestsCoalesce;

#[path = "Test/StopCancelsInFlightAndLateCompletionIsStale.rs"]
mod StopCancelsInFlightAndLateCompletionIsStale;

#[path = "Test/RestartRejectsLateCompletionFromPreviousGeneration.rs"]
mod RestartRejectsLateCompletionFromPreviousGeneration;

#[path = "Test/BoundsRejectExcessAdmissionsAndBoundTheLedger.rs"]
mod BoundsRejectExcessAdmissionsAndBoundTheLedger;

#[path = "Test/PendingChangesAreBoundedAndDrainFlushes.rs"]
mod PendingChangesAreBoundedAndDrainFlushes;

#[path = "Test/TimeoutSettlesTimedOutAndLedgerRecordsIt.rs"]
mod TimeoutSettlesTimedOutAndLedgerRecordsIt;

#[path = "Test/ReconfigureUpdatesSettingsWithoutAdvancingGeneration.rs"]
mod ReconfigureUpdatesSettingsWithoutAdvancingGeneration;

#[path = "Test/OptionsClampBounds.rs"]
mod OptionsClampBounds;

#[path = "Test/RequestedFollowsTruthyEnvironmentGate.rs"]
mod RequestedFollowsTruthyEnvironmentGate;
