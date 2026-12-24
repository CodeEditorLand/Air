/// Emit an OTLP span to the collector (Jaeger at 127.0.0.1:4318), debug
/// builds only; the shared `Console::Telemetry` exporter does the POST.
pub fn Fn(
	Name:&str,

	StartNano:u64,

	EndNano:u64,

	Attributes:&[(&str, &str)],
) {
	if !cfg!(debug_assertions) {
		return;
	}

	Console::Telemetry::Emit::Traces::Span_Gated::Fn(
		Name, "air", StartNano, EndNano, Attributes, None, true,
	);
}
