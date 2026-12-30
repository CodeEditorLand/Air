/// Return a MIME type from the file's final extension, falling back to
/// content magic numbers and `application/octet-stream`.
///
/// Shared web media types come from `Hosted::MIME::FromExtension::Bare::Fn`
/// for the extensions in `SHARED`. `OVERRIDES` are source-language
/// classification spellings that deliberately differ from the bare HTTP type
/// `Hosted::MIME` publishes; `LOCAL` holds Air-only source-language and
/// archive types. Every `Hosted::MIME` row Air classifies is either in
/// `SHARED` or in `OVERRIDES`, and the unit test below keeps that invariant.
pub fn Fn(file_path:&PathBuf, content:&[u8]) -> String {

	match file_path.extension() {
		Some(Extension) => {
			let Extension = Extension.to_string_lossy().to_lowercase();

			let Extension = Extension.as_str();

			if let Some(Value) = Lookup(OVERRIDES, Extension) {
				return Value.to_string();
			}

			if let Some(Value) = Lookup(LOCAL, Extension) {
				return Value.to_string();
			}

			if SHARED.contains(&Extension) {
				if let Some(Value) =
					Hosted::MIME::FromExtension::Bare::Fn(Extension)

				{
					return Value.to_string();
				}
			}

			DetectMIMETypeFromContent(content)
		},

		None => {
			// No extension, try content-based detection
			DetectMIMETypeFromContent(content)
		},
	}
}

/// Rows whose source-language classification deliberately differs from the
/// bare HTTP media type `Hosted::MIME` publishes for the same extension.
const OVERRIDES:&[(&str, &str)] = &[
	("js", "text/javascript"),

	("mjs", "text/javascript"),

	("cjs", "text/javascript"),
];

/// Extensions whose classification is exactly the bare `Hosted::MIME` type.
const SHARED:&[&str] =
	&["css", "htm", "html", "json", "md", "txt", "wasm", "xml"];

/// Air-only source-language and archive types that `Hosted::MIME` does not
/// publish.
const LOCAL:&[(&str, &str)] = &[
	("rs", "text/x-rust"),

	("ts", "text/x-typescript"),

	("tsx", "text/typescript-jsx"),

	("jsx", "text/javascript-jsx"),

	("jsonc", "application/json+comments"),

	("toml", "text/x-toml"),

	("yaml", "text/x-yaml"),

	("yml", "text/x-yaml"),

	("mdx", "text/markdown-jsx"),

	("scss", "text/x-scss"),

	("sass", "text/x-sass"),

	("less", "text/x-less"),

	("py", "text/x-python"),

	("java", "text/x-java"),

	("go", "text/x-go"),

	("sh", "text/x-shellscript"),

	("bash", "text/x-shellscript"),

	("zsh", "text/x-shellscript"),

	("fish", "text/x-shellscript"),

	("rb", "text/x-ruby"),

	("php", "text/x-php"),

	("swift", "text/x-swift"),

	("kt", "text/x-kotlin"),

	("kts", "text/x-kotlin"),

	("scala", "text/x-scala"),

	("cs", "text/x-csharp"),

	("vb", "text/x-vbnet"),

	("f#", "text/x-fsharp"),

	("r", "text/x-r"),

	("lua", "text/x-lua"),

	("pl", "text/x-perl"),

	("ps1", "text/x-powershell"),

	("sql", "text/x-sql"),

	("graphql", "application/graphql"),

	("gql", "application/graphql"),

	("graphqls", "application/graphql"),

	("proto", "text/x-protobuf"),

	("wat", "text/x-wat"),

	("lock", "application/json"),

	("graphqlconfig", "application/json"),

	("graphqlrc", "application/json"),
];

/// First matching row value for `Extension`, if any.
fn Lookup(
	Rows:&'static [(&'static str, &'static str)],

	Extension:&str,
) -> Option<&'static str> {

	Rows.iter().find_map(|(Key, Value)| (*Key == Extension).then_some(*Value))
}

#[cfg(test)]
mod tests {
	use super::{Fn, LOCAL, OVERRIDES, SHARED};

	fn Detect(Extension:&str, Content:&[u8]) -> String {
		Fn(&std::path::PathBuf::from(format!("file.{Extension}")), Content)
	}

	/// Shared extensions resolve through the canonical Hosted table, including
	/// a leading-dot-free upper-case extension.
	#[test]
	fn shared_rows_match_hosted_mime_bare() {
		for Extension in SHARED {
			let Expected = Hosted::MIME::FromExtension::Bare::Fn(Extension)
				.unwrap_or_else(|| {
					panic!("Hosted::MIME lost shared row {Extension}")
				});

			assert_eq!(Detect(Extension, b""), Expected, "{Extension}");

			assert_eq!(
				Detect(&Extension.to_uppercase(), b""),

				Expected,

				"{Extension}"
			);
		}
	}

	/// Every Air-only row is genuinely absent from `Hosted::MIME`, so no local
	/// row silently re-implements a canonical table entry.
	#[test]
	fn local_rows_do_not_duplicate_hosted_mime() {
		for (Extension, Value) in LOCAL {
			assert_eq!(
				Hosted::MIME::FromExtension::Bare::Fn(Extension),

				None,

				"local row {Extension} duplicates Hosted::MIME with {Value}"
			);

			assert_eq!(Detect(Extension, b""), *Value, "{Extension}");
		}
	}

	/// Overrides shadow a canonical Hosted row only when listed explicitly, and
	/// unknown extensions still fall back to content detection.
	#[test]
	fn overrides_shadow_hosted_mime_only_where_documented() {
		for (Extension, Value) in OVERRIDES {
			assert!(
				Hosted::MIME::FromExtension::Bare::Fn(Extension).is_some(),

				"override {Extension} no longer shadows a Hosted::MIME row"
			);

			assert_eq!(Detect(Extension, b""), *Value, "{Extension}");
		}

		assert_eq!(Detect("js", b""), "text/javascript");

		assert_eq!(Detect("ts", b""), "text/x-typescript");

		assert_eq!(Detect("json", b""), "application/json");

		assert_eq!(Detect("png", b"{"), "application/json");

		assert_eq!(
			Detect("png", &[0x89, b'P', b'N', b'G']),

			"application/octet-stream"
		);

		assert_eq!(Detect("unknown", b"#!/bin/sh"), "text/x-shellscript");

		assert_eq!(Detect("unknown", b""), "application/octet-stream");
	}
}

use std::path::PathBuf;

use crate::{
	Indexing::Process::ProcessContent::Detect::DetectMIMETypeFromContent::Fn as DetectMIMETypeFromContent,
	Result,
};
