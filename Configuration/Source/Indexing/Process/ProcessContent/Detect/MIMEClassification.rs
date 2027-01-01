//! # Indexing::Process::ProcessContent::Detect::MIMEClassification: typed MIME classification rows
//!
//! ## Contract
//!
//! - `Class::Enum` is the closed classification origin: `Shared` rows take
//!   their media type from the canonical `Hosted::MIME::FromExtension::Bare`
//!   table, `Override` rows deliberately classify one extension differently
//!   from that table, and `Policy` rows are Air-only source-language and
//!   archive types absent from `Hosted::MIME`.
//! - `Row` is one typed classification row (`Extension`, `MediaType`, `Class`);
//!   `Authored` holds the Air-only policy rows and deliberate overrides,
//!   `Service` the daemon file-service additions layered above `Hosted::MIME`.
//! - `Rows()` returns the effective indexing classification rows: the authored
//!   rows plus one row per extension in the generated upstream projection
//!   `Generated_ContributionLanguage::Rows`
//!   (`Store::Upstream::ContributionLanguage` publish by Rest), classified
//!   Shared when the upstream media type equals
//!   `Hosted::MIME::FromExtension::Bare`, Override when it differs and Policy
//!   when Hosted has no row; an authored row shadows its upstream row (for
//!   example the deliberate `php` spelling).
//! - `Media_Type(Extension)` resolves the effective classification for one
//!   extension: an authored row first, then the generated upstream row; unknown
//!   extensions return `None` so content sniffing decides.
//! - `Service_Media_Type(Extension)` resolves one daemon file-service
//!   extension: `Hosted::MIME` first, then the `Service` policy rows.
//! - `Find(Rows, Extension)` is the one case-insensitive row lookup;
//!   `Validate(Table)` / `Validate_Rows(Rows)` refuse a duplicated extension
//!   and a row whose class contradicts `Hosted::MIME` (`Shared` without a
//!   Hosted row or with a different declared media type, `Override` equal to it
//!   or absent from it, `Policy` present in it).
//!
//! ## Limits
//!
//! - Classification policy only: content sniffing stays in
//!   `DetectMIMETypeFromContent::Fn` and rows never widen `Hosted::MIME`.
//! - Upstream extension media rows derive from the generated projection of
//!   `Store::Upstream::ContributionLanguage`; a stale generated projection is
//!   refreshed by Maintain LanguageAssociations, never edited here.

// Closed classification origin for one media-type row.
Common::Notice::Define_Closed_Module!(
	Class,
	Default = Shared,
	Shared,
	Override,
	Policy
);

/// One typed media-type classification row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
	/// File extension without a leading dot, lower-case.
	pub Extension: &'static str,

	/// Declared media type; empty for authored `Shared` rows whose value comes
	/// from `Hosted::MIME`.
	pub MediaType: &'static str,

	/// Classification origin of the row.
	pub Class: Class::Enum,
}

/// One typed classification table row group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Table {
	/// Ordered classification rows.
	pub Rows: &'static [Row],
}

/// Authored classifier rows: the Air-only source-language and archive policy
/// types plus the deliberate overrides upstream does not spell.
pub static Authored: Table = Table {
	Rows: &[
		Row { Extension: "md", MediaType: "", Class: Class::Enum::Shared },
		Row { Extension: "txt", MediaType: "", Class: Class::Enum::Shared },
		Row { Extension: "wasm", MediaType: "", Class: Class::Enum::Shared },
		Row { Extension: "xml", MediaType: "", Class: Class::Enum::Shared },
		Row {
			Extension: "rs",

			MediaType: "text/x-rust",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "ts",

			MediaType: "text/x-typescript",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "tsx",

			MediaType: "text/typescript-jsx",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "jsx",

			MediaType: "text/javascript-jsx",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "jsonc",

			MediaType: "application/json+comments",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "toml",

			MediaType: "text/x-toml",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "yaml",

			MediaType: "text/x-yaml",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "yml",

			MediaType: "text/x-yaml",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "mdx",

			MediaType: "text/markdown-jsx",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "sass",

			MediaType: "text/x-sass",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "py",

			MediaType: "text/x-python",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "java",

			MediaType: "text/x-java",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "go",

			MediaType: "text/x-go",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "rb",

			MediaType: "text/x-ruby",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "php",

			MediaType: "text/x-php",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "swift",

			MediaType: "text/x-swift",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "kt",

			MediaType: "text/x-kotlin",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "kts",

			MediaType: "text/x-kotlin",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "scala",

			MediaType: "text/x-scala",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "cs",

			MediaType: "text/x-csharp",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "vb",

			MediaType: "text/x-vbnet",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "f#",

			MediaType: "text/x-fsharp",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "r",

			MediaType: "text/x-r",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "lua",

			MediaType: "text/x-lua",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "pl",

			MediaType: "text/x-perl",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "ps1",

			MediaType: "text/x-powershell",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "sql",

			MediaType: "text/x-sql",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "graphql",

			MediaType: "application/graphql",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "gql",

			MediaType: "application/graphql",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "graphqls",

			MediaType: "application/graphql",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "proto",

			MediaType: "text/x-protobuf",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "wat",

			MediaType: "text/x-wat",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "lock",

			MediaType: "application/json",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "graphqlconfig",

			MediaType: "application/json",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "graphqlrc",

			MediaType: "application/json",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "rs",

			MediaType: "text/x-rust",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "ts",

			MediaType: "application/typescript",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "toml",

			MediaType: "application/toml",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "yaml",

			MediaType: "application/x-yaml",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "yml",

			MediaType: "application/x-yaml",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "pdf",

			MediaType: "application/pdf",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "zip",

			MediaType: "application/zip",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "tar",

			MediaType: "application/x-tar",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "gz",

			MediaType: "application/x-tar",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "proto",

			MediaType: "application/x-protobuf",

			Class: Class::Enum::Policy,
		},
	],
};

/// Daemon file-service policy rows layered above `Hosted::MIME`.
pub static Service: Table = Table {
	Rows: &[
		Row {
			Extension: "rs",

			MediaType: "text/x-rust",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "ts",

			MediaType: "application/typescript",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "toml",

			MediaType: "application/toml",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "yaml",

			MediaType: "application/x-yaml",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "yml",

			MediaType: "application/x-yaml",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "pdf",

			MediaType: "application/pdf",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "zip",

			MediaType: "application/zip",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "tar",

			MediaType: "application/x-tar",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "gz",

			MediaType: "application/x-tar",

			Class: Class::Enum::Policy,
		},
		Row {
			Extension: "proto",

			MediaType: "application/x-protobuf",

			Class: Class::Enum::Policy,
		},
	],
};

/// Effective indexing classification rows: authored rows plus the upstream
/// rows derived from the generated `Generated_ContributionLanguage::Rows`
/// projection, sorted in the authored order then the generated row order.
pub fn Rows() -> Vec<Row> {
	let mut Out: Vec<Row> = Authored.Rows.to_vec();

	for Upstream in crate::Generated_ContributionLanguage::Rows {
		if Out
			.iter()
			.any(|Row| Row.Extension.eq_ignore_ascii_case(Upstream.Extension))
		{
			continue;
		}

		let Class =
			match Hosted::MIME::FromExtension::Bare::Fn(Upstream.Extension) {
				Some(MediaType) if MediaType == Upstream.MediaType => {
					Class::Enum::Shared
				},

				Some(_) => Class::Enum::Override,

				None => Class::Enum::Policy,
			};

		Out.push(Row {
			Extension: Upstream.Extension,

			MediaType: Upstream.MediaType,

			Class,
		});
	}

	Out
}

/// Resolve the indexing media type for one extension, or `None` when unknown.
pub fn Media_Type(Extension: &str) -> Option<&'static str> {
	if let Some(Row) = Find(&Authored, Extension) {
		return Media_Type_Of(Row);
	}

	crate::Generated_ContributionLanguage::Rows
		.iter()
		.find(|Row| Row.Extension.eq_ignore_ascii_case(Extension))
		.map(|Row| Row.MediaType)
}

/// Resolve the daemon file-service media type for one extension: `Hosted::MIME`
/// first, then the `Service` policy rows.
pub fn Service_Media_Type(Extension: &str) -> Option<&'static str> {
	if let Some(MediaType) = Hosted::MIME::FromExtension::Bare::Fn(Extension) {
		return Some(MediaType);
	}

	Find(&Service, Extension).map(|Row| Row.MediaType)
}

/// Media type of one authored row: `Shared` rows resolve through
/// `Hosted::MIME`.
fn Media_Type_Of(Row: &Row) -> Option<&'static str> {
	match Row.Class {
		Class::Enum::Shared => {
			Hosted::MIME::FromExtension::Bare::Fn(Row.Extension)
		},

		Class::Enum::Override | Class::Enum::Policy => Some(Row.MediaType),
	}
}

/// First row for `Extension` in `Table`, compared case-insensitively.
pub fn Find<'a>(Table: &'a Table, Extension: &str) -> Option<&'a Row> {
	Table.Rows.iter().find(|Row| Row.Extension.eq_ignore_ascii_case(Extension))
}

/// Validate every row of one authored or service table against `Hosted::MIME`
/// and extension uniqueness.
pub fn Validate(Table: &Table) -> Result<(), String> {
	Validate_Rows(Table.Rows)
}

/// Validate every row of the effective indexing table against `Hosted::MIME`
/// and extension uniqueness.
pub fn Validate_Rows(Rows: &[Row]) -> Result<(), String> {
	for (Index, Row) in Rows.iter().enumerate() {
		if Row.Extension.is_empty() {
			return Err(format!(
				"MIME classification row {Index} has no extension"
			));
		}

		if Rows[..Index]
			.iter()
			.any(|Other| Other.Extension.eq_ignore_ascii_case(Row.Extension))
		{
			return Err(format!(
				"MIME classification repeats extension `{}`",
				Row.Extension
			));
		}

		let Hosted = Hosted::MIME::FromExtension::Bare::Fn(Row.Extension);

		match Row.Class {
			Class::Enum::Shared => {
				match Hosted {
					None => {
						return Err(format!(
							"shared MIME row `{}` is absent from Hosted::MIME",
							Row.Extension
						));
					},

					Some(MediaType)
						if !Row.MediaType.is_empty()
							&& Row.MediaType != MediaType =>
					{
						return Err(format!(
							"shared MIME row `{}` disagrees with Hosted::MIME",
							Row.Extension
						));
					},

					Some(_) => {},
				}
			},

			Class::Enum::Override => {
				match Hosted {
					None => {
						return Err(format!(
							"override row `{}` shadows no Hosted::MIME row",
							Row.Extension
						));
					},

					Some(Shared) if Shared == Row.MediaType => {
						return Err(format!(
							"override row `{}` repeats the Hosted::MIME type",
							Row.Extension
						));
					},

					Some(_) => {
						if Row.MediaType.is_empty() {
							return Err(format!(
								"override row `{}` declares no media type",
								Row.Extension
							));
						}
					},
				}
			},

			Class::Enum::Policy => {
				if Hosted.is_some() {
					return Err(format!(
						"policy row `{}` duplicates a Hosted::MIME row",
						Row.Extension
					));
				}

				if Row.MediaType.is_empty() {
					return Err(format!(
						"policy row `{}` declares no media type",
						Row.Extension
					));
				}
			},
		}
	}

	Ok(())
}
