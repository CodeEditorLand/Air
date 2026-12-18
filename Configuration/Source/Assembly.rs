//! # Air::Assembly: the Air Element's Composite assembly
//!
//! ## What this is
//!
//! The `Composite::Assembly` for Air: the materials it implements and the
//! provider keys it requires and provides.
//!
//! ## Why it exists
//!
//! Every Element is an assembly over Materials. Naming them here lets the
//! backplane fold Air into the same graph as every other Element.
//!
//! ## What it refuses
//!
//! - A material whose Operation is outside its Division.
//! - An assembly with an unnamed material or a duplicate key.

Connective::Element_Assembly! {
	Name: "Air",

	Materials: [
		("Daemon", Motion, "Invoke", "command", "status"),

		("HealthCheck", Evidence, "Verify", "probe", "verdict"),

		("Metrics", Evidence, "Measure", "sample", "series"),

		("Tracing", Evidence, "Explain", "span", "trace"),

		("Updates", Survey, "Acquire", "channel", "artifact"),

		("Authentication", Evidence, "Verify", "credential", "identity"),

		("Indexing", Archive, "Index", "tree", "index"),

		("Plugins", Formation, "Bind", "parts", "plugin")
	],

	Requires: ["clock", "socket"],

	Provides: ["daemon"],
}
