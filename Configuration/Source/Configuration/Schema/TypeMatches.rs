//! # LibraryAir::Configuration::Schema::TypeMatches: report whether `instance` has the JSON type named `Name`

/// Report whether `instance` has the JSON type named `Name`.
pub(crate) fn Fn(Name: &str, instance: &JSONValue) -> bool {
	match Name {
		"object" => instance.is_object(),

		"array" => instance.is_array(),

		"string" => instance.is_string(),

		"boolean" => instance.is_boolean(),

		"null" => instance.is_null(),

		"integer" => {
			instance.is_i64()
				|| instance.is_u64()
				|| instance.as_f64().map(|F| F.fract() == 0.0).unwrap_or(false)
		},

		"number" => instance.is_number(),

		_ => true,
	}
}

use serde_json::{Value as JSONValue, json};
