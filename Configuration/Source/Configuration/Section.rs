//! # LibraryAir::Configuration::Section: the one typed configuration section table
//!
//! ## Contract
//!
//! - `Rows`: every configuration section key once, in section order, with its
//!   `Section`, `Key`, `Kind` and config `Field` path; `Sections` lists the
//!   section names in that order.
//! - `Get_Section(<Config>, <Section>, <Redact>)`: the section's key/value map,
//!   or `None` for a section outside the closed set; `Redact` masks
//!   `Kind::Secret_String` rows to `***REDACTED***`.
//! - `All_Sections(<Config>)`: every section's key/value map in section order
//!   without redaction.
//! - `Apply(<Config>, <Section>, <Updates>)`: apply one update map to a section
//!   through the row's `Kind`: booleans through `Hosted::Text::Flag::Parse`,
//!   `u32`/`u64` through `parse`, strings assigned verbatim, `Optional_String`
//!   cleared by an empty value, `File_Types` split on commas with empty entries
//!   dropped and refused when none remain; an unknown section, unknown key or
//!   malformed value returns `AirError::Configuration` with the exact message
//!   the update path has always emitted.
//! - `Is_Section(<Section>)`: whether the section is one of the declared
//!   sections.
//! - `Parse_Bool`, `Parse_U32`, `Parse_U64`, `Unknown_Key` and `Unknown_Section`
//!   own the typed parsing and the refusal messages, so the ApplicationState
//!   helpers delegate instead of keeping a second copy.
//!
//! ## Limits
//!
//! - Location/value mapping only: no persistence, validation or hot-reload.
//!   `ConfigurationManager` validates, `ApplicationState` persists and
//!   `HotReload` swaps a validated configuration.
//! - The gRPC `GetConfiguration` fallback marker `_grpc_enabled` for an unknown
//!   or empty section is a wire-protocol quirk and stays in its handler; this
//!   table returns `None` for an undeclared section.
//! - Health-check service names (`connections` and the subset lists in
//!   `RunDaemon`), CLI display labels and the `dev_log!` category `grpc` are
//!   different facts and do not live in this table.
//!
//! Schema index: `Section` declares the one section table, its typed parse and
//! error helpers and the module-local `Test` coverage.

/// The typed value shape of one configuration section key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
	/// Boolean (`true`/`false`, `1`/`0`, `yes`/`no`, `on`/`off`).
	Bool,

	/// Unsigned 32-bit integer.
	U32,

	/// Unsigned 64-bit integer.
	U64,

	/// Free-form string.
	String,

	/// Secret string; serialization masks it when redaction is requested.
	Secret_String,

	/// Optional string; an empty update value clears it and an absent value
	/// serializes as the empty string.
	Optional_String,

	/// Comma-separated non-empty string list.
	File_Types,
}

/// One configuration section/key row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
	/// Configuration section name.
	pub Section: &'static str,

	/// Key name inside the section.
	pub Key: &'static str,

	/// Typed value shape.
	pub Kind: Kind,

	/// Config field path (`<SectionField>.<Field>`).
	pub Field: &'static str,
}

macro_rules! Section_Get {
	(Bool, $Config:ident, $Group:ident.$Field:ident, $Redact:ident) => {
		$Config.$Group.$Field.to_string()
	};

	(U32, $Config:ident, $Group:ident.$Field:ident, $Redact:ident) => {
		$Config.$Group.$Field.to_string()
	};

	(U64, $Config:ident, $Group:ident.$Field:ident, $Redact:ident) => {
		$Config.$Group.$Field.to_string()
	};

	(String, $Config:ident, $Group:ident.$Field:ident, $Redact:ident) => {
		$Config.$Group.$Field.clone()
	};

	(Secret_String, $Config:ident, $Group:ident.$Field:ident, $Redact:ident) => {
		match $Redact {
			true => "***REDACTED***".to_string(),

			false => $Config.$Group.$Field.clone(),
		}
	};

	(Optional_String, $Config:ident, $Group:ident.$Field:ident, $Redact:ident) => {
		$Config.$Group.$Field.clone().unwrap_or_default()
	};

	(File_Types, $Config:ident, $Group:ident.$Field:ident, $Redact:ident) => {
		$Config.$Group.$Field.join(",")
	};
}

macro_rules! Section_Apply {
	(Bool, $Config:ident, $Group:ident.$Field:ident, $Key:literal, $Value:ident) => {
		$Config.$Group.$Field =
			crate::Configuration::Section::Parse_Bool($Key, $Value)?;
	};

	(U32, $Config:ident, $Group:ident.$Field:ident, $Key:literal, $Value:ident) => {
		$Config.$Group.$Field =
			crate::Configuration::Section::Parse_U32($Key, $Value)?;
	};

	(U64, $Config:ident, $Group:ident.$Field:ident, $Key:literal, $Value:ident) => {
		$Config.$Group.$Field =
			crate::Configuration::Section::Parse_U64($Key, $Value)?;
	};

	(String, $Config:ident, $Group:ident.$Field:ident, $Key:literal, $Value:ident) => {
		$Config.$Group.$Field = $Value.clone();
	};

	(Secret_String, $Config:ident, $Group:ident.$Field:ident, $Key:literal, $Value:ident) => {
		$Config.$Group.$Field = $Value.clone();
	};

	(Optional_String, $Config:ident, $Group:ident.$Field:ident, $Key:literal, $Value:ident) => {
		$Config.$Group.$Field = if $Value.is_empty() {
			None
		} else {
			Some($Value.clone())
		};
	};

	(File_Types, $Config:ident, $Group:ident.$Field:ident, $Key:literal, $Value:ident) => {
		let Parts: Vec<String> = $Value
			.split(',')
			.map(|Each| Each.trim().to_string())
			.filter(|Each| !Each.is_empty())
			.collect();

		if Parts.is_empty() {
			return Err(crate::AirError::Configuration(format!(
				"Invalid value for '{}': at least one file type is required",
				$Key
			)));
		}

		$Config.$Group.$Field = Parts;
	};
}

/// Declares the one authored configuration section table and generates its
/// `Sections`/`Rows` metadata, `Is_Section`, `Get_Section`, `All_Sections` and
/// `Apply` projections from the same rows.
macro_rules! Config_Section_Table {
	($(
		$Section:literal {
			$(
				$Key:literal => $Kind:ident => $Group:ident.$Field:ident
			),* $(,)?
		}
	),+ $(,)?
	) => {
		/// Every configuration section in declaration order.
		pub const Sections: &[&str] = &[$($Section),+];

		/// Every configuration section/key row in declaration order.
		pub const Rows: &[Row] = &[
			$(
				$(
					Row {
						Section: $Section,

						Key: $Key,

						Kind: Kind::$Kind,

						Field: concat!(
							stringify!($Group),
							".",
							stringify!($Field)
						),
					},
				)*
			)+
		];

		/// Whether `Section` is one of the declared configuration sections.
		pub fn Is_Section(Section: &str) -> bool {
			Sections.contains(&Section)
		}

		/// The key/value map of one declared section, or `None` when `Section` is
		/// outside the closed set; `Redact` masks the secret rows.
		pub fn Get_Section(
			Config: &AirConfig,

			Section: &str,

			Redact: bool,
		) -> Option<BBTreeMap<String, String>> {
			let mut Out = BBTreeMap::new();

			match Section {
				$(
					$Section => {
						$(
							Out.insert(
								$Key.to_string(),
								Section_Get!($Kind, Config, $Group.$Field, Redact),
							);
						)*
					},
				)+

				_ => return None,
			}

			Some(Out)
		}

		/// Every declared section's key/value map in section order, without
		/// redaction.
		pub fn All_Sections(
			Config: &AirConfig,
		) -> Vec<(&'static str, BBTreeMap<String, String>)> {
			let mut Out = Vec::new();

			for &Section in Sections {
				if let Some(Map) = Get_Section(Config, Section, false) {
					Out.push((Section, Map));
				}
			}

			Out
		}

		/// Apply `Updates` to `Config` for `Section`; unknown sections and keys
		/// and malformed values are refused with `AirError::Configuration`.
		pub fn Apply(
			Config: &mut AirConfig,

			Section: &str,

			Updates: &BBTreeMap<String, String>,
		) -> Result<()> {
			for (Key, Value) in Updates {
				match Section {
					$(
						$Section => {
							match Key.as_str() {
								$(
									$Key => {
										Section_Apply!(
											$Kind, Config, $Group.$Field, $Key, Value
										);
									},
								)*

								_ => return Err(Unknown_Key(Section, Key)),
							}
						},
					)+

					_ => return Err(Unknown_Section(Section)),
				}
			}

			Ok(())
		}
	};
}

Config_Section_Table! {
	"grpc" {
		"bind_address" => String => gRPC.BindAddress,
		"max_connections" => U32 => gRPC.MaxConnections,
		"request_timeout_secs" => U64 => gRPC.RequestTimeoutSecs,
	},

	"authentication" {
		"enabled" => Bool => Authentication.Enabled,
		"credentials_path" => Secret_String => Authentication.CredentialsPath,
		"token_expiration_hours" => U32 => Authentication.TokenExpirationHours,
		"max_sessions" => U32 => Authentication.MaxSessions,
	},

	"updates" {
		"enabled" => Bool => Updates.Enabled,
		"check_interval_hours" => U32 => Updates.CheckIntervalHours,
		"update_server_url" => String => Updates.UpdateServerURL,
		"auto_download" => Bool => Updates.AutoDownload,
		"auto_install" => Bool => Updates.AutoInstall,
		"channel" => String => Updates.Channel,
	},

	"downloader" {
		"enabled" => Bool => Downloader.Enabled,
		"max_concurrent_downloads" => U32 => Downloader.MaxConcurrentDownloads,
		"download_timeout_secs" => U64 => Downloader.DownloadTimeoutSecs,
		"max_retries" => U32 => Downloader.MaxRetries,
		"cache_directory" => String => Downloader.CacheDirectory,
	},

	"indexing" {
		"enabled" => Bool => Indexing.Enabled,
		"max_file_size_mb" => U32 => Indexing.MaxFileSizeMb,
		"file_types" => File_Types => Indexing.FileTypes,
		"update_interval_minutes" => U32 => Indexing.UpdateIntervalMinutes,
		"index_directory" => String => Indexing.IndexDirectory,
		"max_parallel_indexing" => U32 => Indexing.MaxParallelIndexing,
	},

	"logging" {
		"level" => String => Logging.Level,
		"file_path" => Optional_String => Logging.FilePath,
		"console_enabled" => Bool => Logging.ConsoleEnabled,
		"max_file_size_mb" => U32 => Logging.MaxFileSizeMb,
		"max_files" => U32 => Logging.MaxFiles,
	},

	"performance" {
		"memory_limit_mb" => U32 => Performance.MemoryLimitMb,
		"cpu_limit_percent" => U32 => Performance.CPULimitPercent,
		"disk_limit_mb" => U32 => Performance.DiskLimitMb,
		"background_task_interval_secs" => U64 => Performance.BackgroundTaskIntervalSecs,
	},
}

/// Parse a boolean (`true`/`false`, `1`/`0`, `yes`/`no`, `on`/`off`).
///
/// # Errors
///
/// Returns `AirError::Configuration` when the value is not a boolean flag.
pub fn Parse_Bool(Key: &str, Value: &str) -> Result<bool> {
	match Hosted::Text::Flag::Parse(Value) {
		Some(Flag) => Ok(Flag),

		None => Err(AirError::Configuration(format!(
			"Invalid boolean value '{}' for '{}'",
			Value, Key
		))),
	}
}

/// Parse an unsigned 32-bit integer.
///
/// # Errors
///
/// Returns `AirError::Configuration` when the value does not parse as `u32`.
pub fn Parse_U32(Key: &str, Value: &str) -> Result<u32> {
	Value.parse::<u32>().map_err(|e| {
		AirError::Configuration(format!(
			"Invalid integer value '{}' for '{}': {}",
			Value, Key, e
		))
	})
}

/// Parse an unsigned 64-bit integer.
///
/// # Errors
///
/// Returns `AirError::Configuration` when the value does not parse as `u64`.
pub fn Parse_U64(Key: &str, Value: &str) -> Result<u64> {
	Value.parse::<u64>().map_err(|e| {
		AirError::Configuration(format!(
			"Invalid integer value '{}' for '{}': {}",
			Value, Key, e
		))
	})
}

/// Build the error for a key the section does not define.
pub fn Unknown_Key(Section: &str, Key: &str) -> AirError {
	AirError::Configuration(format!(
		"Unknown configuration key '{}' for section '{}'",
		Key, Section
	))
}

/// Build the error for a section outside the closed set.
pub fn Unknown_Section(Section: &str) -> AirError {
	AirError::Configuration(format!(
		"Unknown configuration section: {}",
		Section
	))
}

#[cfg(test)]
mod Test;

use bbtree::unsync::BBTreeMap;

use crate::{
	AirError,
	Configuration::AirConfiguration::ConfigurationAirConfiguration as AirConfig,
	Result,
};
