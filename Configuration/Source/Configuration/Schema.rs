//! # LibraryAir::Configuration::Schema: JSON Schema generation and validation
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

pub mod GenerateSchema;

pub mod Validate;

pub mod ValidateInto;

pub mod TypeMatches;
