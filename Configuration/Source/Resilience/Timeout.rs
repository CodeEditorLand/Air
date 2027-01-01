//! # LibraryAir::Resilience::Timeout: cascading deadline management
//!
//! ## Contract
//!
//! - `new(<OperationTimeout>) -> Self`: sets the operation timeout with no
//!   global deadline over `Hosted::Time::System_Clock`.
//! - `With_Clock(<OperationTimeout>, <Clock>) -> Self`: the same manager over
//!   an injected `Hosted::Time::Clock`.
//! - `WithDeadline(<GlobalDeadline>, <OperationTimeout>, <Clock>) -> Self`:
//!   sets both; the deadline is a monotonic uptime reading from `Clock`.
//! - `ValidateTimeout(<Timeout>) -> Result<(), String>` and
//!   `ValidateTimeoutResult(<Timeout>) -> Result<Duration, String>`: refuse a
//!   zero timeout or one over 3600 s (mechanism: `Result`).
//! - `RemainingTimeout() -> Duration`: the minimum of `operation_timeout` and
//!   the time left to the global deadline, or `operation_timeout` with no
//!   deadline.
//! - `EffectiveTimeout() -> Duration`: `RemainingTimeout` validated, falling
//!   back to 30 s on an invalid value or panic (mechanism: `catch_unwind`).
//! - `DeadlinePassed() -> bool`: `true` when the global deadline has passed,
//!   `false` with no deadline.
//! - `Remaining() -> Option<Duration>`, `EffectiveTimeout` and `IsExceeded()`
//!   are panic-safe wrappers: `Remaining` returns `None` on panic, `IsExceeded`
//!   returns `true` on panic.
//! - `GetGlobalDeadline() -> Option<Duration>` (monotonic uptime) and
//!   `GetOperationTimeout() -> Duration`: return the stored fields.
//!
//! ## Limits
//!
//! - `ValidateTimeout` compares whole seconds (`as_secs`), so a value such as
//!   3600.5 s passes.
//! - The manager computes budgets only; it does not cancel or interrupt work.
//! - `catch_unwind` does not catch aborts (`panic = "abort"`).
//! - `Remaining()` returns `Some(0)` once the deadline has passed.

#[path = "Timeout/New.rs"]
pub mod New;

#[path = "Timeout/Remaining.rs"]
pub mod Remaining;

#[path = "Timeout/Deadline.rs"]
pub mod Deadline;

/// Timeout manager with optional cascading global deadline.
pub struct ResilienceTimeout {
	/// Optional global deadline as monotonic uptime from `Clock`.
	global_deadline: Option<Duration>,

	/// Per-operation timeout.
	operation_timeout: Duration,

	/// Injected monotonic clock for deadline comparisons.
	Clock: Arc<dyn Hosted::Time::Clock>,
}

use std::{sync::Arc, time::Duration};

use crate::dev_log;
