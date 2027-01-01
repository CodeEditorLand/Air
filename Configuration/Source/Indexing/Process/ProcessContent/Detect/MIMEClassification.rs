//! # Indexing::Process::ProcessContent::Detect::MIMEClassification: typed MIME classification rows
//!
//! ## Contract
//!
//! - `Class::Enum` is the closed classification origin: `Shared` rows take
//!   their media type from the canonical `Hosted::MIME::FromExtension::Bare`
//!   table, `Override` rows deliberately classify one extension differently
//!   from that table, and `Policy` rows are Air-only source-language and
//!   archive types absent from `Hosted::MIME`.
//! - `Row` is one typed classification row (`Extension`, `MediaType`,
//!   `Class`); `Indexing` is the indexing classifier table and `Service` the
//!   daemon file-service additions layered above `Hosted::MIME`.
//! - `Media_Type(Extension)` resolves one row of the indexing table: `Shared`
//!   rows resolve through `Hosted::MIME::FromExtension::Bare::Fn`, `Override`
//!   and `Policy` rows return their declared media type; unknown extensions
//!   return `None` so content sniffing decides.
//! - `Service_Media_Type(Extension)` resolves one daemon file-service
//!   extension: `Hosted::MIME` first, then the `Service` policy rows.
//! - `Find(Rows, Extension)` is the one case-insensitive row lookup;
//!   `Validate()` refuses a duplicated extension and a row whose class
//!   contradicts `Hosted::MIME` (`Shared` without a Hosted row, `Override`
//!   equal to it or absent from it, `Policy` present in it).
//!
//! ## Limits
//!
//! - Classification policy only: content sniffing stays in
//!   `DetectMIMETypeFromContent::Fn` and rows never widen `Hosted::MIME`.

// Closed classification origin for one media-type row.
Common::Notice::Define_Closed_Module!(Class, Default = Shared, Shared, Override, Policy);

/// One typed media-type classification row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
	/// File extension without a leading dot, lower-case.
	pub Extension:&'static str,
	/// Declared media type; empty for `Shared` rows whose value comes from
	/// `Hosted::MIME`.
	pub MediaType:&'static str,
	/// Classification origin of the row.
	pub Class:Class::Enum,
}

/// One typed classification table row group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Table {
	/// Ordered classification rows.
	pub Rows:&'static [Row],
}

/// Indexing classifier rows: the shared Hosted selection, the source-language
/// overrides and the Air-only policy types.
pub static Indexing:Table = Table {
	Rows:&[
		Row { Extension:"css", MediaType:"", Class:Class::Enum::Shared },
		Row { Extension:"htm", MediaType:"", Class:Class::Enum::Shared },
		Row { Extension:"html", MediaType:"", Class:Class::Enum::Shared },
		Row { Extension:"json", MediaType:"", Class:Class::Enum::Shared },
		Row { Extension:"md", MediaType:"", Class:Class::Enum::Shared },
		Row { Extension:"txt", MediaType:"", Class:Class::Enum::Shared },
		Row { Extension:"wasm", MediaType:"", Class:Class::Enum::Shared },
		Row { Extension:"xml", MediaType:"", Class:Class::Enum::Shared },
		Row { Extension:"js", MediaType:"text/javascript", Class:Class::Enum::Override },
		Row { Extension:"mjs", MediaType:"text/javascript", Class:Class::Enum::Override },
		Row { Extension:"cjs", MediaType:"text/javascript", Class:Class::Enum::Override },
		Row { Extension:"rs", MediaType:"text/x-rust", Class:Class::Enum::Policy },
		Row { Extension:"ts", MediaType:"text/x-typescript", Class:Class::Enum::Policy },
		Row { Extension:"tsx", MediaType:"text/typescript-jsx", Class:Class::Enum::Policy },
		Row { Extension:"jsx", MediaType:"text/javascript-jsx", Class:Class::Enum::Policy },
		Row { Extension:"jsonc", MediaType:"application/json+comments", Class:Class::Enum::Policy },
		Row { Extension:"toml", MediaType:"text/x-toml", Class:Class::Enum::Policy },
		Row { Extension:"yaml", MediaType:"text/x-yaml", Class:Class::Enum::Policy },
		Row { Extension:"yml", MediaType:"text/x-yaml", Class:Class::Enum::Policy },
		Row { Extension:"mdx", MediaType:"text/markdown-jsx", Class:Class::Enum::Policy },
		Row { Extension:"scss", MediaType:"text/x-scss", Class:Class::Enum::Policy },
		Row { Extension:"sass", MediaType:"text/x-sass", Class:Class::Enum::Policy },
		Row { Extension:"less", MediaType:"text/x-less", Class:Class::Enum::Policy },
		Row { Extension:"py", MediaType:"text/x-python", Class:Class::Enum::Policy },
		Row { Extension:"java", MediaType:"text/x-java", Class:Class::Enum::Policy },
		Row { Extension:"go", MediaType:"text/x-go", Class:Class::Enum::Policy },
		Row { Extension:"sh", MediaType:"text/x-shellscript", Class:Class::Enum::Policy },
		Row { Extension:"bash", MediaType:"text/x-shellscript", Class:Class::Enum::Policy },
		Row { Extension:"zsh", MediaType:"text/x-shellscript", Class:Class::Enum::Policy },
		Row { Extension:"fish", MediaType:"text/x-shellscript", Class:Class::Enum::Policy },
		Row { Extension:"rb", MediaType:"text/x-ruby", Class:Class::Enum::Policy },
		Row { Extension:"php", MediaType:"text/x-php", Class:Class::Enum::Policy },
		Row { Extension:"swift", MediaType:"text/x-swift", Class:Class::Enum::Policy },
		Row { Extension:"kt", MediaType:"text/x-kotlin", Class:Class::Enum::Policy },
		Row { Extension:"kts", MediaType:"text/x-kotlin", Class:Class::Enum::Policy },
		Row { Extension:"scala", MediaType:"text/x-scala", Class:Class::Enum::Policy },
		Row { Extension:"cs", MediaType:"text/x-csharp", Class:Class::Enum::Policy },
		Row { Extension:"vb", MediaType:"text/x-vbnet", Class:Class::Enum::Policy },
		Row { Extension:"f#", MediaType:"text/x-fsharp", Class:Class::Enum::Policy },
		Row { Extension:"r", MediaType:"text/x-r", Class:Class::Enum::Policy },
		Row { Extension:"lua", MediaType:"text/x-lua", Class:Class::Enum::Policy },
		Row { Extension:"pl", MediaType:"text/x-perl", Class:Class::Enum::Policy },
		Row { Extension:"ps1", MediaType:"text/x-powershell", Class:Class::Enum::Policy },
		Row { Extension:"sql", MediaType:"text/x-sql", Class:Class::Enum::Policy },
		Row { Extension:"graphql", MediaType:"application/graphql", Class:Class::Enum::Policy },
		Row { Extension:"gql", MediaType:"application/graphql", Class:Class::Enum::Policy },
		Row { Extension:"graphqls", MediaType:"application/graphql", Class:Class::Enum::Policy },
		Row { Extension:"proto", MediaType:"text/x-protobuf", Class:Class::Enum::Policy },
		Row { Extension:"wat", MediaType:"text/x-wat", Class:Class::Enum::Policy },
		Row { Extension:"lock", MediaType:"application/json", Class:Class::Enum::Policy },
		Row { Extension:"graphqlconfig", MediaType:"application/json", Class:Class::Enum::Policy },
		Row { Extension:"graphqlrc", MediaType:"application/json", Class:Class::Enum::Policy },
	],
};

/// Daemon file-service policy rows layered above `Hosted::MIME`.
pub static Service:Table = Table {
	Rows:&[
		Row { Extension:"rs", MediaType:"text/x-rust", Class:Class::Enum::Policy },
		Row { Extension:"ts", MediaType:"application/typescript", Class:Class::Enum::Policy },
		Row { Extension:"toml", MediaType:"application/toml", Class:Class::Enum::Policy },
		Row { Extension:"yaml", MediaType:"application/x-yaml", Class:Class::Enum::Policy },
		Row { Extension:"yml", MediaType:"application/x-yaml", Class:Class::Enum::Policy },
		Row { Extension:"pdf", MediaType:"application/pdf", Class:Class::Enum::Policy },
		Row { Extension:"zip", MediaType:"application/zip", Class:Class::Enum::Policy },
		Row { Extension:"tar", MediaType:"application/x-tar", Class:Class::Enum::Policy },
		Row { Extension:"gz", MediaType:"application/x-tar", Class:Class::Enum::Policy },
		Row { Extension:"proto", MediaType:"application/x-protobuf", Class:Class::Enum::Policy },
	],
};

/// Resolve the indexing media type for one extension, or `None` when unknown.
pub fn Media_Type(Extension:&str) -> Option<&'static str> {
	let Row = Find(&Indexing, Extension)?;

	match Row.Class {
		Class::Enum::Shared => {
			Hosted::MIME::FromExtension::Bare::Fn(Row.Extension)
		},

		Class::Enum::Override | Class::Enum::Policy => Some(Row.MediaType),
	}
}

/// Resolve the daemon file-service media type for one extension: `Hosted::MIME`
/// first, then the `Service` policy rows.
pub fn Service_Media_Type(Extension:&str) -> Option<&'static str> {
	if let Some(MediaType) = Hosted::MIME::FromExtension::Bare::Fn(Extension) {
		return Some(MediaType);
	}

	Find(&Service, Extension).map(|Row| Row.MediaType)
}

/// First row for `Extension` in `Table`, compared case-insensitively.
pub fn Find<'a>(Table:&'a Table, Extension:&str) -> Option<&'a Row> {
	Table
		.Rows
		.iter()
		.find(|Row| Row.Extension.eq_ignore_ascii_case(Extension))
}

/// Validate every row of `Table` against `Hosted::MIME` and extension
/// uniqueness.
pub fn Validate(Table:&Table) -> Result<(), String> {
	for (Index, Row) in Table.Rows.iter().enumerate() {
		if Table.Rows[..Index]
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
				if Hosted.is_none() {
					return Err(format!(
						"shared MIME row `{}` is absent from Hosted::MIME",
						Row.Extension
					));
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

					Some(_) => {},
				}
			},

			Class::Enum::Policy => {
				if Hosted.is_some() {
					return Err(format!(
						"policy row `{}` duplicates a Hosted::MIME row",
						Row.Extension
					));
				}
			},
		}
	}

	Ok(())
}
