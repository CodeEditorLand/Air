//! # LibraryAir::Configuration::Schema::Validate: validate `instance` against a Draft-07 `schema`; returns every violation with its JSON path, or `Ok(())` when the instance conforms

/// Validate `instance` against a Draft-07 `schema`; returns every violation
/// with its JSON path, or `Ok(())` when the instance conforms.
pub fn Fn(schema: &JSONValue, instance: &JSONValue) -> Result<(), Vec<String>> {
	let mut Errors = Vec::new();

	ValidateInto(schema, instance, "$".to_string(), &mut Errors);

	if Errors.is_empty() { Ok(()) } else { Err(Errors) }
}

use serde_json::{Value as JSONValue, json};

use crate::Configuration::Schema::ValidateInto::Fn as ValidateInto;
