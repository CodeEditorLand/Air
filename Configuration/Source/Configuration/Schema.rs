//! # Air::Configuration::Schema: JSON Schema generation and validation
//!
//! ## Contract
//!
//! - `GenerateSchema() -> JSONValue`: a Draft-07 JSON Schema object whose
//!   property names match the serialised `AirConfiguration` field names
//!   (`SchemaVersion`, `Profile`, `gRPC`, `Authentication`, `Updates`,
//!   `Downloader`, `Indexing`, `Logging`, `Performance`) and `required`
//!   (`SchemaVersion`, `Profile`).
//! - `Validate(<Schema>, <Instance>) -> Result<(), Vec<String>>`: checks
//!   `type`, `enum`, `pattern`, `minimum`, `maximum`, `required`, `properties`,
//!   `items` and the custom `format: "hostname-port"` (`host:port` with a
//!   non-empty host and a port in `1..=65535`); unknown keywords are ignored;
//!   every violation is reported with its JSON path.
//!
//! ## Limits
//!
//! - Draft-07 keywords outside the list above (`oneOf`, `allOf`, `$ref`,
//!   `additionalProperties`, string `format` other than `hostname-port`) are
//!   not enforced.
//! - `GenerateSchema` is hand-maintained; it is not derived from the structs,
//!   so a new field must be added here by hand.

use serde_json::{Value as JSONValue, json};

/// Generate the Draft-07 JSON Schema for `AirConfiguration`.
///
/// The returned object describes `SchemaVersion`, `Profile` and every
/// sub-configuration section (gRPC, Authentication, Updates, Downloader,
/// Indexing, Logging, Performance) with their types, enums, ranges and
/// formats, and requires `SchemaVersion` and `Profile`.
pub fn GenerateSchema() -> JSONValue {

	json!({
		"$schema": "http://json-schema.org/draft-07/schema#",
		"description": "Configuration schema for Air daemon",
		"properties": {
			"Authentication": {
				"description": "Authentication configuration",
				"properties": {
					"CredentialsPath": {"type": "string"},
					"Enabled": {"type": "boolean"},
					"MaxSessions": {
						"maximum": 1000,
						"minimum": 1,
						"type": "integer"
					},
					"TokenExpirationHours": {
						"maximum": 8760,
						"minimum": 1,
						"type": "integer"
					}
				},
				"type": "object"
			},
			"Downloader": {
				"properties": {
					"CacheDirectory": {"type": "string"},
					"DownloadTimeoutSecs": {
						"maximum": 3600,
						"minimum": 10,
						"type": "integer"
					},
					"Enabled": {"type": "boolean"},
					"MaxConcurrentDownloads": {
						"maximum": 50,
						"minimum": 1,
						"type": "integer"
					},
					"MaxRetries": {
						"maximum": 10,
						"minimum": 0,
						"type": "integer"
					}
				},
				"type": "object"
			},
			"Indexing": {
				"properties": {
					"Enabled": {"type": "boolean"},
					"FileTypes": {
						"items": {"type": "string"},
						"type": "array"
					},
					"IndexDirectory": {"type": "string"},
					"MaxFileSizeMb": {
						"maximum": 1024,
						"minimum": 1,
						"type": "integer"
					},
					"MaxParallelIndexing": {
						"maximum": 64,
						"minimum": 1,
						"type": "integer"
					},
					"UpdateIntervalMinutes": {
						"maximum": 1440,
						"minimum": 1,
						"type": "integer"
					}
				},
				"type": "object"
			},
			"Logging": {
				"properties": {
					"ConsoleEnabled": {"type": "boolean"},
					"FilePath": {"type": ["string", "null"]},
					"Level": {
						"enum": ["trace", "debug", "info", "warn", "error"],
						"type": "string"
					},
					"MaxFileSizeMb": {
						"maximum": 1000,
						"minimum": 1,
						"type": "integer"
					},
					"MaxFiles": {
						"maximum": 50,
						"minimum": 1,
						"type": "integer"
					}
				},
				"type": "object"
			},
			"Performance": {
				"properties": {
					"BackgroundTaskIntervalSecs": {
						"maximum": 3600,
						"minimum": 1,
						"type": "integer"
					},
					"CPULimitPercent": {
						"maximum": 100,
						"minimum": 10,
						"type": "integer"
					},
					"DiskLimitMb": {
						"maximum": 102400,
						"minimum": 100,
						"type": "integer"
					},
					"MemoryLimitMb": {
						"maximum": 16384,
						"minimum": 64,
						"type": "integer"
					}
				},
				"type": "object"
			},
			"Profile": {
				"description": "Profile name (dev, staging, prod, custom)",
				"enum": ["dev", "staging", "prod", "custom"],
				"type": "string"
			},
			"SchemaVersion": {
				"description": "Configuration schema version for migration tracking",
				"pattern": "^\\d+\\.\\d+\\.\\d+$",
				"type": "string"
			},
			"Updates": {
				"properties": {
					"AutoDownload": {"type": "boolean"},
					"AutoInstall": {"type": "boolean"},
					"Channel": {
						"enum": ["stable", "insiders", "preview"],
						"type": "string"
					},
					"CheckIntervalHours": {
						"maximum": 168,
						"minimum": 1,
						"type": "integer"
					},
					"Enabled": {"type": "boolean"},
					"UpdateServerURL": {
						"pattern": "^https://",
						"type": "string"
					}
				},
				"type": "object"
			},
			"gRPC": {
				"description": "gRPC server configuration",
				"properties": {
					"BindAddress": {
						"description": "gRPC server bind address",
						"format": "hostname-port",
						"type": "string"
					},
					"MaxConnections": {
						"maximum": 10000,
						"minimum": 10,
						"type": "integer"
					},
					"RequestTimeoutSecs": {
						"maximum": 3600,
						"minimum": 1,
						"type": "integer"
					}
				},
				"type": "object"
			}
		},
		"required": ["SchemaVersion", "Profile"],
		"title": "Air Configuration Schema",
		"type": "object"
	})
}

/// Validate `instance` against a Draft-07 `schema`; returns every violation
/// with its JSON path, or `Ok(())` when the instance conforms.
pub fn Validate(
	schema:&JSONValue,

	instance:&JSONValue,
) -> Result<(), Vec<String>> {

	let mut Errors = Vec::new();

	ValidateInto(schema, instance, "$".to_string(), &mut Errors);

	if Errors.is_empty() { Ok(()) } else { Err(Errors) }
}

/// Validate `instance` at `path` against `schema`, collecting violations.
fn ValidateInto(
	schema:&JSONValue,

	instance:&JSONValue,

	path:String,

	errors:&mut Vec<String>,
) {

	let Some(Object) = schema.as_object() else {
		return;
	};

	if let Some(Expected) = Object.get("type") {
		let Matches = match Expected {
			JSONValue::String(Name) => TypeMatches(Name, instance),

			JSONValue::Array(Names) => {
				Names
					.iter()
					.filter_map(JSONValue::as_str)
					.any(|Name| TypeMatches(Name, instance))
			},

			_ => true,
		};

		if !Matches {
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

	if let Some(Pattern) = Object.get("pattern").and_then(JSONValue::as_str) {
		if let Some(Text) = instance.as_str() {
			match regex::Regex::new(Pattern) {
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

	if let Some("hostname-port") =
		Object.get("format").and_then(JSONValue::as_str)

	{
		if let Some(Text) = instance.as_str() {
			let Valid = Text
				.rsplit_once(':')
				.map(|(Host, Port)| {
					!Host.is_empty()

						&& Port.parse::<u16>().map(|P| P > 0).unwrap_or(false)
				})
				.unwrap_or(false);

			if !Valid {
				errors.push(format!("{}: '{}' is not a host:port", path, Text));
			}
		}
	}

	if let Some(Required) = Object.get("required").and_then(JSONValue::as_array)

	{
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

	if let (Some(Properties), Some(Map)) = (
		Object.get("properties").and_then(JSONValue::as_object),

		instance.as_object(),
	) {
		for (Name, Sub) in Properties {
			if let Some(Value) = Map.get(Name) {
				ValidateInto(Sub, Value, format!("{}.{}", path, Name), errors);
			}
		}
	}

	if let (Some(Items), Some(Array)) =
		(Object.get("items"), instance.as_array())

	{
		for (Index, Value) in Array.iter().enumerate() {
			ValidateInto(Items, Value, format!("{}[{}]", path, Index), errors);
		}
	}
}

/// Report whether `instance` has the JSON type named `Name`.
fn TypeMatches(Name:&str, instance:&JSONValue) -> bool {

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
