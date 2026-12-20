//! # Assembly: the Air Element's Composite assembly
//!
//! ## Contract
//!
//! - `Compositional::Element_Assembly! { Name: "Air", Materials: [...], Requires:
//!   ["clock", "socket"], Provides: ["daemon"] }`: declares the eight materials
//!   Air implements and the provider keys it requires and provides.
//! - `MUST` give every material a name, a Division, an Operation and a
//!   non-empty input/output pair; `MUST NOT` duplicate a material key
//!   (mechanism: macro expansion at compile time).
//! - Refuses a material whose Operation is outside its Division (mechanism:
//!   macro expansion at compile time).
//!
//! ## Limits
//!
//! - Declaration only: the macro records the assembly; it starts nothing and
//!   checks no runtime capability.

Compositional::Element_Assembly! {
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
