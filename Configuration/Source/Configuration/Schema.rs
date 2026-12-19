//! # Air::Configuration::Schema: JSON Schema generation
//!
//! ## What this is
//!
//! `GenerateSchema()` returns a Draft-07 JSON Schema describing every field
//! of `AirConfiguration` (grpc, authentication, updates, downloader, indexing,
//! logging, performance) with types, enums, ranges and formats; used by
//! `ConfigurationManager::SchemaValidate` and exportable for editors or CI.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a pure generator; validation belongs to the
//!   configuration manager.

use serde_json::{Value as JSONValue, json};

/// Generate the JSON Schema (Draft-07) for `AirConfiguration`.
/// The returned object describes every sub-configuration section
/// (grpc, authentication, updates, downloader, indexing, logging,
/// performance) with their types, enums, ranges, and formats.
pub fn GenerateSchema() -> JSONValue {
	json!({
		"$schema": "http://json-schema.org/draft-07/schema#",
		"description": "Configuration schema for Air daemon",
		"properties": {
			"SchemaVersion": {
				"description": "Configuration schema version for migration tracking",
				"pattern": "^\\d+\\.\\d+\\.\\d+$",
				"type": "string"
			},
			"authentication": {
				"description": "Authentication configuration",
				"properties": {
					"CredentialsPath": {"type": "string"},
					"MaxSessions": {
						"maximum": 1000,
						"minimum": 1,
						"type": "integer"
					},
					"TokenExpirationHours": {
						"maximum": 8760,
						"minimum": 1,
						"type": "integer"
					},
					"enabled": {"type": "boolean"}
				},
				"type": "object"
			},
			"downloader": {
				"properties": {
					"CacheDirectory": {"type": "string"},
					"DownloadTimeoutSecs": {
						"maximum": 3600,
						"minimum": 10,
						"type": "integer"
					},
					"MaxConcurrentDownloads": {
						"maximum": 50,
						"minimum": 1,
						"type": "integer"
					},
					"MaxRetries": {
						"maximum": 10,
						"minimum": 0,
						"type": "integer"
					},
					"enabled": {"type": "boolean"}
				},
				"type": "object"
			},
			"grpc": {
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
			},
			"indexing": {
				"properties": {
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
					"UpdateIntervalMinutes": {
						"maximum": 1440,
						"minimum": 1,
						"type": "integer"
					},
					"enabled": {"type": "boolean"}
				},
				"type": "object"
			},
			"logging": {
				"properties": {
					"ConsoleEnabled": {"type": "boolean"},
					"FilePath": {"type": ["string", "null"]},
					"MaxFileSizeMb": {
						"maximum": 1000,
						"minimum": 1,
						"type": "integer"
					},
					"MaxFiles": {
						"maximum": 50,
						"minimum": 1,
						"type": "integer"
					},
					"level": {
						"enum": ["trace", "debug", "info", "warn", "error"],
						"type": "string"
					}
				},
				"type": "object"
			},
			"performance": {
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
			"profile": {
				"description": "Profile name (dev, staging, prod, custom)",
				"enum": ["dev", "staging", "prod", "custom"],
				"type": "string"
			},
			"updates": {
				"properties": {
					"AutoDownload": {"type": "boolean"},
					"AutoInstall": {"type": "boolean"},
					"CheckIntervalHours": {
						"maximum": 168,
						"minimum": 1,
						"type": "integer"
					},
					"UpdateServerUrl": {
						"pattern": "^https://",
						"type": "string"
					},
					"channel": {
						"enum": ["stable", "insiders", "preview"],
						"type": "string"
					},
					"enabled": {"type": "boolean"}
				},
				"type": "object"
			}
		},
		"required": ["SchemaVersion", "profile"],
		"title": "Air Configuration Schema",
		"type": "object"
	})
}
