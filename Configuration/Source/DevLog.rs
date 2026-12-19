//! # Air::DevLog: tag-filtered development logging
//!
//! ## What this is
//!
//! `dev_log!` logging controlled by the `Trace` environment variable
//! (`Trace=lifecycle,grpc`, `all`, `short` compressed/deduped, or per-tag);
//! the same tags work in Mountain, Air and Wind/Sky. Tags cover `vfs`, `ipc`,
//! `config`, `lifecycle`, `storage`, `extensions`, `update`, `grpc`,
//! `indexing`, `http`, `daemon`, `security`, `metrics`, `air`, `resilience`
//! and `bootstrap`.
//!
//! `otel_span!` emits a span for this tier through the shared
//! `Console::Telemetry` exporter (service `land-editor-air`, scope `land.air`).
//!
//! ## What it refuses
//!
//! - Output when `Trace` is unset: the daemon stays silent.

/// Log a tagged dev message. Only prints if the tag is enabled via
/// Trace.
///
/// In `short` mode: aliases long paths, deduplicates consecutive identical
/// lines.
#[macro_export]
macro_rules! dev_log {
	($Tag:expr, $($Argument:tt)*) => {
		if Console::DevLog::IsEnabled($Tag) {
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
		Name,
		"air",
		StartNano,
		EndNano,
		Attributes,
		None,
		true,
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
