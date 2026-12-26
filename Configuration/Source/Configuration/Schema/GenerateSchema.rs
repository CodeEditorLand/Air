/// Generate the Draft-07 JSON Schema for `AirConfiguration`.
///
/// The returned object describes `SchemaVersion`, `Profile` and every
/// sub-configuration section (gRPC, Authentication, Updates, Downloader,
/// Indexing, Logging, Performance) with their types, enums, ranges and
/// formats, and requires `SchemaVersion` and `Profile`.
pub fn Fn() -> JSONValue {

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

use serde_json::{Value as JSONValue, json};
