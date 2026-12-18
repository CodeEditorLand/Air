//! # Template: Air's crate-specific lexemes
//!
//! ## What this is
//!
//! The local `A!` lexicon for Air's typed error conversions, nanosecond clock
//! and wire-metric parsing. Air's `AirError` variants take a formatted
//! message, not a bare `String`, so the shared `Try`/`Context` String policy
//! cannot name them; the metrics map is `HashMap<String, String>`, not
//! `serde_json::Value`, so the shared `Texted`/`Numbered` atoms cannot name
//! it either. The gRPC boundary turns service errors into `tonic::Status`, a
//! third error vocabulary the shared shapes do not name.
//!
//! ## Why it exists
//!
//! Air wraps `std::io`/`serde`/`tokio` errors into `AirError::{Internal,
//! Configuration, FileSystem, Network, Authentication}` at hundreds of call
//! sites; each variant's shape is declared once here. The daemon ships its
//! metrics as string-valued pairs, so one `Metric` shape owns the
//! parse-or-zero rule.
//!
//! ## What it refuses
//!
//! - A shape whose fold fails: refused at the shape's name span.
//! - Anything outside the declared shapes: `A!` has only these arms.

use FactoryMacro::L;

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
