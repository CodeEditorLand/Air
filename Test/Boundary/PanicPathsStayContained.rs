//! # LibraryAir::Test::Boundary::PanicPathsStayContained: panic paths stay contained
//!
//! ## Contract
//!
//! - `Panic_Paths_Stay_Contained()`: the panic-prone Air paths stay contained:
//!   `Timeout`/`TraceGenerator` wrap fallible calls in `catch_unwind`,
//!   `MetricsCollector.ValidateAggregation` logs a poisoned aggregator lock and
//!   returns `Ok(())`, and `Binary`'s metrics export is wrapped in
//!   `catch_unwind` with a `# ERROR:` line.
//!
//! ## Limits
//!
//! - Scans text markers in the split leaves, not a Rust AST.

#[test]
fn Panic_Paths_Stay_Contained() {

	let Timeout = std::fs::read_to_string(concat!(
		env!("CARGO_MANIFEST_DIR"),

		"/Configuration/Source/Resilience/Timeout/Remaining/Remaining2.rs"
	))
	.expect("read Timeout Remaining leaf");

	for Marker in [
		"std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {",

		"self.remaining()",

		".unwrap_or_else(|e| {",

		"\"error: [TimeoutManager] Panic in Remaining: {:?}\",",
	] {
		assert!(
			Timeout.contains(Marker),

			"Timeout leaves: missing source marker {Marker:?}"
		);
	}

	let Trace = std::fs::read_to_string(concat!(
		env!("CARGO_MANIFEST_DIR"),

		"/Configuration/Source/Tracing/TraceGenerator/Methods/Identity/GenerateTraceID.rs"
	))
	.expect("read TraceGenerator GenerateTraceID leaf");

	for Marker in [
		"std::panic::catch_unwind(|| uuid::Uuid::new_v4().to_string())",

		"error: [Tracing] Panic in GenerateTraceID, using \\",
	] {
		assert!(
			Trace.contains(Marker),

			"TraceGenerator leaves: missing source marker {Marker:?}"
		);
	}

	let Metrics = std::fs::read_to_string(concat!(
		env!("CARGO_MANIFEST_DIR"),

		"/Configuration/Source/Metrics/MetricsCollector/New/ValidateAggregation.rs"
	))
	.expect("read MetricsCollector ValidateAggregation leaf");

	for Marker in [
		"match self.aggregator.lock() {",

		"Failed to acquire aggregation validator \\",

		"Ok(())",
	] {
		assert!(
			Metrics.contains(Marker),

			"MetricsCollector leaves: missing source marker {Marker:?}"
		);
	}

	let Binary = std::fs::read_to_string(concat!(
		env!("CARGO_MANIFEST_DIR"),

		"/Configuration/Source/Binary/MetricsExport/HandleMetricsRequest.rs"
	))
	.expect("read Binary HandleMetricsRequest leaf");

	for Marker in [
		"std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {",

		"format!(\"# ERROR: Metrics export too large (max: 10MB)\\n\")",
	] {
		assert!(
			Binary.contains(Marker),

			"Binary leaves: missing source marker {Marker:?}"
		);
	}
}
