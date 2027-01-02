//! # LibraryAir::Configuration::Schema::ValidateInto: validate `instance` at `path` against `schema`, collecting violations

/// Validate `instance` at `path` against `schema`, collecting violations.
pub(crate) fn Fn(
	schema: &JSONValue,

	instance: &JSONValue,

	path: String,

	errors: &mut Vec<String>,
) {
	let Some(Object) = schema.as_object() else {
		return;
	};

	if let Some(Expected) = Object.get("type") {
		if !(match Expected {
			JSONValue::String(Name) => TypeMatches(Name, instance),

			JSONValue::Array(Names) => {
				Names
					.iter()
					.filter_map(JSONValue::as_str)
					.any(|Name| TypeMatches(Name, instance))
			},

			_ => true,
		}) {
			errors.push(format!("{}: expected type {}", path, Expected));

			return;
		}
	}

	if let Some(JSONValue::Array(Allowed)) = Object.get("enum") {
		if !Allowed.iter().any(|Each| Each == instance) {
			errors.push(format!(
				"{}: value is not one of {}",
				path,
				JSONValue::Array(Allowed.clone())
			));
		}
	}

	if let Some(Pattern) = A!(Object |> Key("pattern") |> Texted) {
		if let Some(Text) = instance.as_str() {
			match Hosted::Regex::Compile::Fn(Pattern) {
				Ok(Re) => {
					if !Re.is_match(Text) {
						errors.push(format!(
							"{}: '{}' does not match pattern {}",
							path, Text, Pattern
						));
					}
				},

				Err(e) => {
					errors.push(format!(
						"{}: invalid schema pattern {}: {}",
						path, Pattern, e
					));
				},
			}
		}
	}

	if let Some(Minimum) = Object.get("minimum").and_then(JSONValue::as_f64) {
		if let Some(Number) = instance.as_f64() {
			if Number < Minimum {
				errors.push(format!(
					"{}: {} is below minimum {}",
					path, Number, Minimum
				));
			}
		}
	}

	if let Some(Maximum) = Object.get("maximum").and_then(JSONValue::as_f64) {
		if let Some(Number) = instance.as_f64() {
			if Number > Maximum {
				errors.push(format!(
					"{}: {} is above maximum {}",
					path, Number, Maximum
				));
			}
		}
	}

	if let Some("hostname-port") = A!(Object |> Key("format") |> Texted) {
		if let Some(Text) = instance.as_str() {
			if !Text
				.rsplit_once(':')
				.map(|(Host, Port)| {
					!Host.is_empty()
						&& Port.parse::<u16>().map(|P| P > 0).unwrap_or(false)
				})
				.unwrap_or(false)
			{
				errors.push(format!("{}: '{}' is not a host:port", path, Text));
			}
		}
	}

	if let Some(Required) = A!(Object |> Key("required") |> Listed) {
		if let Some(Map) = instance.as_object() {
			for Name in Required.iter().filter_map(JSONValue::as_str) {
				if !Map.contains_key(Name) {
					errors.push(format!(
						"{}: missing required property '{}'",
						path, Name
					));
				}
			}
		}
	}

	if let (Some(Properties), Some(Map)) =
		(A!(Object |> Key("properties") |> Objected), instance.as_object())
	{
		for (Name, Sub) in Properties {
			if let Some(Value) = Map.get(Name) {
				Fn(Sub, Value, format!("{}.{}", path, Name), errors);
			}
		}
	}

	if let (Some(Items), Some(Array)) =
		(Object.get("items"), instance.as_array())
	{
		for (Index, Value) in Array.iter().enumerate() {
			Fn(Items, Value, format!("{}[{}]", path, Index), errors);
		}
	}
}

use serde_json::{Value as JSONValue, json};

use crate::Configuration::Schema::TypeMatches::Fn as TypeMatches;
