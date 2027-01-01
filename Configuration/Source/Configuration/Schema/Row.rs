//! # LibraryAir::Configuration::Schema::Row: the typed Draft-07 schema rows for `AirConfiguration`
//!
//! ## Contract
//!
//! - `FieldType::Enum` is the closed family of JSON Schema property kinds the
//!   schema projection renders: `String`, `Boolean`, `Integer`, `StringOrNull`
//!   and `StringArray`; `Field` carries one property row (`Name`, `Kind`,
//!   optional `Minimum`/`Maximum`, `Values`, `Pattern`, `Format`,
//!   `Description`).
//! - `Section` carries one typed top-level object row (`Name`, `Description`,
//!   `Fields`); `Document` carries the schema URI, title, description, required
//!   root names, root `Fields` and `Sections`.
//! - `Const` is the one typed schema row owner: `GenerateSchema::Fn` renders
//!   its rows into the Draft-07 JSON object and the schema test cross-checks
//!   every serialized `AirConfiguration` field against it (no hand JSON schema
//!   literal and no parallel field list).
//!
//! ## Limits
//!
//! - Field names, kinds, bounds, enum labels, patterns and formats are authored
//!   schema policy; validation execution stays with `Schema::Validate`.

// One JSON Schema property kind a typed field row renders.
Common::Notice::Define_Closed_Module!(
	FieldType,
	Default = String,
	String,
	Boolean,
	Integer,
	StringOrNull,
	StringArray
);

/// One typed JSON Schema property row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Field {
	/// Property name as serialized in `AirConfiguration`.
	pub Name: &'static str,

	/// JSON Schema property kind.
	pub Kind: FieldType::Enum,

	/// Inclusive integer minimum, when the kind is `Integer`.
	pub Minimum: Option<i64>,

	/// Inclusive integer maximum, when the kind is `Integer`.
	pub Maximum: Option<i64>,

	/// Closed enum labels, when the property is constrained to a set.
	pub Values: &'static [&'static str],

	/// Regular-expression pattern, when constrained.
	pub Pattern: &'static str,

	/// Named string format (`hostname-port`), when constrained.
	pub Format: &'static str,

	/// Property description text, when present.
	pub Description: &'static str,
}

impl Field {
	/// Empty field row carrying its name and kind.
	pub const fn New(Name: &'static str, Kind: FieldType::Enum) -> Self {
		Self {
			Name,

			Kind,

			Minimum: None,

			Maximum: None,

			Values: &[],

			Pattern: "",

			Format: "",

			Description: "",
		}
	}

	/// Set the inclusive integer range.
	pub const fn Bounded(self, Minimum: i64, Maximum: i64) -> Self {
		let mut Out = self;

		Out.Minimum = Some(Minimum);

		Out.Maximum = Some(Maximum);

		Out
	}

	/// Set the closed enum labels.
	pub const fn Values(self, Values: &'static [&'static str]) -> Self {
		let mut Out = self;

		Out.Values = Values;

		Out
	}

	/// Set the regular-expression pattern.
	pub const fn Pattern(self, Pattern: &'static str) -> Self {
		let mut Out = self;

		Out.Pattern = Pattern;

		Out
	}

	/// Set the named string format.
	pub const fn Format(self, Format: &'static str) -> Self {
		let mut Out = self;

		Out.Format = Format;

		Out
	}

	/// Set the property description text.
	pub const fn Description(self, Description: &'static str) -> Self {
		let mut Out = self;

		Out.Description = Description;

		Out
	}
}

/// One typed top-level configuration section row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Section {
	/// Section name as serialized in `AirConfiguration`.
	pub Name: &'static str,

	/// Section description text, when present.
	pub Description: &'static str,

	/// Ordered property rows of the section.
	pub Fields: &'static [Field],
}

/// One typed Draft-07 schema document row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Document {
	/// Draft-07 `$schema` URI.
	pub Schema: &'static str,

	/// Schema title.
	pub Title: &'static str,

	/// Schema description.
	pub Description: &'static str,

	/// Required root property names.
	pub Required: &'static [&'static str],

	/// Root scalar property rows (`SchemaVersion`, `Profile`).
	pub Fields: &'static [Field],

	/// Top-level section rows.
	pub Sections: &'static [Section],
}

/// The one typed Draft-07 schema row owner for `AirConfiguration`.
pub const Const: Document = Document {
	Schema: "http://json-schema.org/draft-07/schema#",

	Title: "Air Configuration Schema",

	Description: "Configuration schema for Air daemon",

	Required: &["SchemaVersion", "Profile"],

	Fields: &[
		Field::New("SchemaVersion", FieldType::Enum::String)
			.Pattern("^\\d+\\.\\d+\\.\\d+$")
			.Description("Configuration schema version for migration tracking"),
		Field::New("Profile", FieldType::Enum::String)
			.Values(&["dev", "staging", "prod", "custom"])
			.Description("Profile name (dev, staging, prod, custom)"),
	],

	Sections: &[
		Section {
			Name: "Authentication",

			Description: "Authentication configuration",

			Fields: &[
				Field::New("CredentialsPath", FieldType::Enum::String),
				Field::New("Enabled", FieldType::Enum::Boolean),
				Field::New("MaxSessions", FieldType::Enum::Integer)
					.Bounded(1, 1000),
				Field::New("TokenExpirationHours", FieldType::Enum::Integer)
					.Bounded(1, 8760),
			],
		},
		Section {
			Name: "Downloader",

			Description: "",

			Fields: &[
				Field::New("CacheDirectory", FieldType::Enum::String),
				Field::New("DownloadTimeoutSecs", FieldType::Enum::Integer)
					.Bounded(10, 3600),
				Field::New("Enabled", FieldType::Enum::Boolean),
				Field::New("MaxConcurrentDownloads", FieldType::Enum::Integer)
					.Bounded(1, 50),
				Field::New("MaxRetries", FieldType::Enum::Integer)
					.Bounded(0, 10),
			],
		},
		Section {
			Name: "Indexing",

			Description: "",

			Fields: &[
				Field::New("Enabled", FieldType::Enum::Boolean),
				Field::New("FileTypes", FieldType::Enum::StringArray),
				Field::New("IndexDirectory", FieldType::Enum::String),
				Field::New("MaxFileSizeMb", FieldType::Enum::Integer)
					.Bounded(1, 1024),
				Field::New("MaxParallelIndexing", FieldType::Enum::Integer)
					.Bounded(1, 64),
				Field::New("UpdateIntervalMinutes", FieldType::Enum::Integer)
					.Bounded(1, 1440),
			],
		},
		Section {
			Name: "Logging",

			Description: "",

			Fields: &[
				Field::New("ConsoleEnabled", FieldType::Enum::Boolean),
				Field::New("FilePath", FieldType::Enum::StringOrNull),
				Field::New("Level", FieldType::Enum::String)
					.Values(&["trace", "debug", "info", "warn", "error"]),
				Field::New("MaxFileSizeMb", FieldType::Enum::Integer)
					.Bounded(1, 1000),
				Field::New("MaxFiles", FieldType::Enum::Integer).Bounded(1, 50),
			],
		},
		Section {
			Name: "Performance",

			Description: "",

			Fields: &[
				Field::New(
					"BackgroundTaskIntervalSecs",
					FieldType::Enum::Integer,
				)
				.Bounded(1, 3600),
				Field::New("CPULimitPercent", FieldType::Enum::Integer)
					.Bounded(10, 100),
				Field::New("DiskLimitMb", FieldType::Enum::Integer)
					.Bounded(100, 102400),
				Field::New("MemoryLimitMb", FieldType::Enum::Integer)
					.Bounded(64, 16384),
			],
		},
		Section {
			Name: "Updates",

			Description: "",

			Fields: &[
				Field::New("AutoDownload", FieldType::Enum::Boolean),
				Field::New("AutoInstall", FieldType::Enum::Boolean),
				Field::New("Channel", FieldType::Enum::String)
					.Values(&["stable", "insiders", "preview"]),
				Field::New("CheckIntervalHours", FieldType::Enum::Integer)
					.Bounded(1, 168),
				Field::New("Enabled", FieldType::Enum::Boolean),
				Field::New("UpdateServerURL", FieldType::Enum::String)
					.Pattern("^https://"),
			],
		},
		Section {
			Name: "gRPC",

			Description: "gRPC server configuration",

			Fields: &[
				Field::New("BindAddress", FieldType::Enum::String)
					.Format("hostname-port")
					.Description("gRPC server bind address"),
				Field::New("MaxConnections", FieldType::Enum::Integer)
					.Bounded(10, 10000),
				Field::New("RequestTimeoutSecs", FieldType::Enum::Integer)
					.Bounded(1, 3600),
			],
		},
	],
};
