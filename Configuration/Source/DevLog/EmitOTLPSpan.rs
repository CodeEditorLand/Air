//! # LibraryAir::DevLog::EmitOTLPSpan: emit an OTLP span to the collector (Jaeger at 127.0.0.1:4318), debug builds only; the shared `Console::Telemetry` exporter does the POST

/// Emit an OTLP span to the collector (Jaeger at 127.0.0.1:4318), debug
/// builds only; the shared `Console::Telemetry` exporter does the POST. The
/// body is compiled only with `debug_assertions`, so a release build carries no
/// call to the exporter.
pub fn Fn(
	Name: &str,

	StartNano: u64,

	EndNano: u64,

	Attributes: &[(&str, &str)],
) {
	#[cfg(debug_assertions)]
	Console::Telemetry::Emit::Traces::Span_Gated::Fn(
		Name, "air", StartNano, EndNano, Attributes, None, true,
	);
}
