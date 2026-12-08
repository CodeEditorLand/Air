//! # AirConfiguration::Struct: Main configuration structure
//!
//! ## What this is
//!
//! Main configuration structure
//!
//! ## What it refuses
//!
//! - A second home: this type lives in this file alone, so the definition
//!   cannot drift from a copy elsewhere in the configuration.

use serde::{Deserialize, Serialize};

use crate::Configuration::AirConfiguration::{
	AuthConfig::AuthConfig,
	DownloadConfig::DownloadConfig,
	IndexingConfig::IndexingConfig,
	LoggingConfig::LoggingConfig,
	PerformanceConfig::PerformanceConfig,
	UpdateConfig::UpdateConfig,
};

// =============================================================================
// Configuration Main Structure
// =============================================================================

/// Main configuration structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	/// Configuration schema version for migration tracking
	#[serde(default = "default_schema_version")]
	pub SchemaVersion:String,

	/// Profile name (dev, staging, prod, custom)
	#[serde(default = "default_profile")]
	pub Profile:String,

	/// gRPC server configuration
	pub gRPC:GrpcConfig,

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
