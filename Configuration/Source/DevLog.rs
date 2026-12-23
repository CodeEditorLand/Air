//! # LibraryAir::DevLog: tag-filtered development logging
//!
//! ## Contract
//!
//! - `dev_log!(<Tag>, <Format>, ...)`: writes a tagged line through
//!   `Console::DevLog::Fn` only when `<Tag>` is enabled.
//! - `otel_span!(<Name>, <Start>[, <Attrs>])`: emits an OTLP span from
//!   `<Start>` to now for an Air handler.
//! - `NowNano() -> u64`: wall-clock nanoseconds since the UNIX epoch.
//! - `EmitOTLPSpan(<Name>, <StartNano>, <EndNano>, <Attributes>)`: posts a span
//!   through `Console::Telemetry::Span_Gated` with scope `air`; a no-op when
//!   `debug_assertions` is off.
//! - `MUST` honour the `Trace` environment variable (`all`, `short`, or a
//!   comma-separated tag list such as `lifecycle,grpc`) through
//!   `Console::DevLog::IsEnabled`.
//! - `SetConsoleEnabled(<enabled>)` updates the live `Logging.ConsoleEnabled`
//!   gate: when false, `dev_log!` emits nothing even when the tag is enabled.
//! - `MUST NOT` print when `Trace` leaves the tag disabled (mechanism: the
//!   `IsEnabled` guard in `dev_log!`).
//!
//! ## Limits
//!
//! - Span emission is compiled out of release builds; nothing guarantees a
//!   collector is listening.
//! - Tags cover `vfs`, `ipc`, `config`, `lifecycle`, `storage`, `extensions`,
//!   `update`, `grpc`, `indexing`, `http`, `daemon`, `security`, `metrics`,
//!   `air`, `resilience` and `bootstrap`; an unknown tag is left to
//!   `Console::DevLog` to reject or ignore.

use std::sync::atomic::{AtomicBool, Ordering};

/// Live `Logging.ConsoleEnabled` gate for `dev_log!`.
static ConsoleEnabledState:AtomicBool = AtomicBool::new(true);

/// Update the live console gate from `Logging.ConsoleEnabled`.
pub fn SetConsoleEnabled(enabled:bool) {
	ConsoleEnabledState.store(enabled, Ordering::Release);
}

/// Whether `dev_log!` may write to the console.
pub fn ConsoleEnabled() -> bool { ConsoleEnabledState.load(Ordering::Acquire) }

/// Log a tagged dev message when `<Tag>` is enabled via `Trace`.
///
/// In `short` mode long paths are aliased and consecutive identical lines are
/// deduplicated.
#[macro_export]
macro_rules! dev_log {

	($Tag:expr, $($Argument:tt)*) => {
		if $crate::DevLog::ConsoleEnabled()

			&& Console::DevLog::IsEnabled($Tag)

		{
			Console::DevLog::Fn($Tag, &format!($($Argument)*));
		}
	};
}

/// Wall-clock nanoseconds since the UNIX epoch (shared `Console::Telemetry`).
pub fn NowNano() -> u64 { Console::Telemetry::Timestamp() }

/// Emit an OTLP span to the collector (Jaeger at 127.0.0.1:4318), debug
/// builds only; the shared `Console::Telemetry` exporter does the POST.
pub fn EmitOTLPSpan(
	Name:&str,

	StartNano:u64,

	EndNano:u64,

	Attributes:&[(&str, &str)],
) {
	if !cfg!(debug_assertions) {
		return;
	}

	Console::Telemetry::Span_Gated(
		Name, "air", StartNano, EndNano, Attributes, None, true,
	);
}

/// Convenience macro: emit an OTLP span for an Air daemon handler.
/// Usage: `otel_span!("air:indexFile", StartNano, &[("path", &SomePath)]);`
#[macro_export]
macro_rules! otel_span {
	($Name:expr, $Start:expr, $Attrs:expr) => {
		$crate::DevLog::EmitOTLPSpan(
			$Name,
			$Start,
			$crate::DevLog::NowNano(),
			$Attrs,
		)
	};

	($Name:expr, $Start:expr) => {
		$crate::DevLog::EmitOTLPSpan(
			$Name,
			$Start,
			$crate::DevLog::NowNano(),
			&[],
		)
	};
}

#[cfg(test)]
mod Test {
	use super::{ConsoleEnabled, SetConsoleEnabled};

	/// The live console gate follows `SetConsoleEnabled`.
	#[test]
	fn console_gate_toggles() {
		SetConsoleEnabled(false);

		assert!(!ConsoleEnabled());

		SetConsoleEnabled(true);

		assert!(ConsoleEnabled());
	}
}
