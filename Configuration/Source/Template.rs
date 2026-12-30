//! # Template: Air's crate-specific lexemes
//!
//! ## Contract
//!
//! - `A!` expands the shared Factory lexicon plus the crate-specific shapes
//!   declared here: `Internal`, `Internal_Status`, `Authentication`,
//!   `Configuration`, `Configuration_Formatted`, `FileSystem`, `Serialization`,
//!   `Network`, `Nanoseconds`, `Metric`.
//! - `Internal`, `Internal_Status`, `Authentication` map a `Result` error to
//!   `AirError::Internal`, `tonic::Status::internal` and
//!   `AirError::Authentication` respectively, stringifying the error.
//! - `Configuration`, `FileSystem`, `Serialization`, `Network` prefix the
//!   stringified error with `<Message>`; `Configuration_Formatted` uses
//!   `format!(<Format>, <Arg>, error)`.
//! - `Nanoseconds` converts a time value with `duration_since(UNIX_EPOCH)` and
//!   defaults to `0` when the time precedes the epoch.
//! - `Metric` reads `<Key>` from the map, parses it as `f64` and defaults to
//!   `0.0` when missing or unparseable.
//! - Refuses any lexeme outside the shared Factory lexicon and the shapes
//!   declared here when the macro expands (mechanism: `L!` shape table).
//!
//! ## Limits
//!
//! - `Metric` silently maps a missing or malformed value to `0.0`; it does not
//!   report the parse failure.
//! - `Nanoseconds` does not reject pre-epoch times; they become `0`.
//! - A shape's fold that fails to compile is reported at the shape's name span
//!   by the macro, not by this file.
//!
//! Because: `AirError` variants take a formatted message rather than a bare
//! `String`, the metrics map is `BBTreeMap<String, String>` rather than
//! `serde_json::Value`, and the gRPC boundary uses `tonic::Status`, so the
//! shared `Try`/`Context` and `Texted`/`Numbered` lexemes cannot name them.

L! {
	local A

	shape Internal(Value) = quote {
		(#Value).map_err(|Each| crate::AirError::Internal(Each.to_string()))
	};

	shape Internal_Status(Value) = quote {
		(#Value).map_err(|Each| ::tonic::Status::internal(Each.to_string()))
	};

	shape Authentication(Value) = quote {
		(#Value).map_err(|Each| crate::AirError::Authentication(Each.to_string()))
	};

	shape Configuration(Value, Message) = quote {
		(#Value).map_err(|Each| crate::AirError::Configuration(format!("{}: {}", #Message, Each)))
	};

	shape Configuration_Formatted(Value, Format, Arg) = quote {
		(#Value).map_err(|Each| crate::AirError::Configuration(format!(#Format, #Arg, Each)))
	};

	shape FileSystem(Value, Message) = quote {
		(#Value).map_err(|Each| crate::AirError::FileSystem(format!("{}: {}", #Message, Each)))
	};

	shape Serialization(Value, Message) = quote {
		(#Value).map_err(|Each| crate::AirError::Serialization(format!("{}: {}", #Message, Each)))
	};

	shape Network(Value, Message) = quote {
		(#Value).map_err(|Each| crate::AirError::Network(format!("{}: {}", #Message, Each)))
	};

	shape Nanoseconds(Value) = quote {
		(#Value).duration_since(::std::time::UNIX_EPOCH).unwrap_or_default().as_nanos()
	};

	shape Metric(Value, Key) = quote {
		(#Value).get(#Key).and_then(|Each| Each.parse::<f64>().ok()).unwrap_or(0.0)
	};
}

use Lexeme::L;
