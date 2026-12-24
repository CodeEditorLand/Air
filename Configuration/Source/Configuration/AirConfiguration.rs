//! # LibraryAir::Configuration::AirConfiguration: the configuration schema
//!
//! ## Contract
//!
//! - `Struct`: the whole stored configuration: schema version, profile, and the
//!   authentication, updates, downloader, indexing, logging, performance and
//!   gRPC sections, each with its own defaults.
//! - `Default for Struct`: populates every field from the same `Default*`
//!   functions used by the serde field defaults.
//! - `MUST` keep `SchemaVersion` and `Profile` populated: serde defaults supply
//!   `"1.0.0"` and `"dev"` when absent (mechanism: `#[serde(default =
//!   "...")]`).
//!
//! ## Limits
//!
//! - This file stores and defaults values; it does not validate them.
//!   `ConfigurationManager` owns validation: `SchemaValidate` applies the
//!   generated Draft-07 schema through `Schema::Validate`, and the hand-written
//!   checks are partial: `ValidatePath` only rejects empty paths, `..`,
//!   UNC/network prefixes and null bytes; credentials, cache and index paths
//!   are checked only when their section is `Enabled`; `FileTypes` is checked
//!   only for a non-empty list with non-empty entries.
//!
//! Implementation detail: the private `Default*` functions below supply serde
//! field defaults and the `Default for Struct` initialisers; each is used only
//! by the field or section beside it and is kept there to keep defaults in one
//! place.

use serde::{Deserialize, Serialize};

// =============================================================================
// Configuration Main Structure
// =============================================================================

use crate::Configuration::AirConfiguration::Default::AuthConfig::Struct as AuthConfig;
use crate::Configuration::AirConfiguration::Default3::DownloadConfig::Struct as DownloadConfig;
use crate::Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig;
use crate::Configuration::AirConfiguration::Default5::LoggingConfig::Struct as LoggingConfig;
use crate::Configuration::AirConfiguration::Default6::PerformanceConfig::Struct as PerformanceConfig;
use crate::Configuration::AirConfiguration::Default2::UpdateConfig::Struct as UpdateConfig;
use crate::Configuration::AirConfiguration::Default::GRPCConfig::Struct as gRPCConfig;

pub mod Methods;

pub mod Default;

pub mod Default2;

pub mod Default3;

pub mod Default4;

pub mod Default5;

pub mod Default6;

/// Main configuration structure; every field has a serde default.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	/// Configuration schema version for migration tracking (default
	/// `"1.0.0"`).
	#[serde(default = "crate::Configuration::AirConfiguration::Default::DefaultSchemaVersion::Fn")]
	pub SchemaVersion:String,

	/// Profile name (`dev`, `staging`, `prod`, `custom`; default `"dev"`).
	#[serde(default = "crate::Configuration::AirConfiguration::Default::DefaultProfile::Fn")]
	pub Profile:String,

	/// gRPC server configuration
	pub gRPC:gRPCConfig,

	/// Authentication configuration
	pub Authentication:AuthConfig,

	/// Update configuration
	pub Updates:UpdateConfig,

	/// Download configuration
	pub Downloader:DownloadConfig,

	/// Indexing configuration
	pub Indexing:IndexingConfig,

	/// Logging configuration
	pub Logging:LoggingConfig,

	/// Performance configuration
	pub Performance:PerformanceConfig,
}
