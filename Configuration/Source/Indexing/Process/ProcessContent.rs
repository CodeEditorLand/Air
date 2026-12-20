//! # Air::Indexing::Process::ProcessContent: encoding, MIME and tokens
//!
//! ## Contract
//!
//! - `DetectEncoding(<Content>) -> Option<String>`: returns a label from the
//!   leading BOM (`UTF-8 (BOM)`, `UTF-16 (BE)`, `UTF-16 (LE)`), `ASCII` when
//!   every byte is ASCII, or `UTF-8` otherwise; `None` for empty content.
//! - `DetectMIMEType(<FilePath>, <Content>) -> String`: lowercased extension
//!   lookup with content-magic fallback, or `application/octet-stream` when
//!   unrecognized.
//! - `DetectLanguage(<FilePath>) -> Option<String>`: extension lookup, or
//!   shebang lookup when the path has no extension.
//! - `TokenizeContent`, `SanitizeContent`, `ContentToString`,
//!   `IsBinaryContent`, `GetLineCount`, `GetCharCount` and `TruncateContent`:
//!   text helpers over content.
//! - Refuses non-UTF-8 bytes: `ContentToString` returns `AirError::FileSystem`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `DetectEncoding` checks the UTF-16 LE BOM before the UTF-32 LE BOM, so a
//!   UTF-32 LE file is reported as `UTF-16 (LE)`; there is no BOM-free
//!   UTF-16/32 detection.
//! - `DetectMIMEType` matches only the final extension, so the multi-dot table
//!   keys such as `graphqlconfig.yaml` never match.
//! - `DetectLanguage` tries a shebang only when the path has no extension.
//! - `IsBinaryContent` inspects at most the first 8000 bytes.

use std::path::PathBuf;

use crate::Result;

/// Return an encoding label from the leading BOM, `ASCII` when all bytes are
/// ASCII, or `UTF-8` otherwise; `None` for empty content.
pub fn DetectEncoding(content:&[u8]) -> Option<String> {

	if content.is_empty() {
		return None;
	}

	// Check for BOM markers
	if content.starts_with(&[0xEF, 0xBB, 0xBF]) {
		return Some("UTF-8 (BOM)".to_string());
	}

	if content.starts_with(&[0xFE, 0xFF]) {
		return Some("UTF-16 (BE)".to_string());
	}

	if content.starts_with(&[0xFF, 0xFE]) {
		return Some("UTF-16 (LE)".to_string());
	}

	if content.starts_with(&[0x00, 0x00, 0xFE, 0xFF]) {
		return Some("UTF-32 (BE)".to_string());
	}

	if content.starts_with(&[0xFF, 0xFE, 0x00, 0x00]) {
		return Some("UTF-32 (LE)".to_string());
	}

	// Check if all bytes are ASCII
	if content.iter().all(|&b| b.is_ascii()) {
		return Some("ASCII".to_string());
	}

	// Assume UTF-8 for other cases
	Some("UTF-8".to_string())
}

/// Return a MIME type from the file's final extension, falling back to
/// content magic numbers and `application/octet-stream`.
pub fn DetectMIMEType(file_path:&PathBuf, content:&[u8]) -> String {

	match file_path.extension() {
		Some(Extension) => {
			Compositional::Lookup! {
				Match: Extension.to_string_lossy().to_lowercase().as_str(),

				Rows: {
					"rs" => "text/x-rust".to_string(),

					"ts" => "text/x-typescript".to_string(),

					"tsx" => "text/typescript-jsx".to_string(),

					"js" => "text/javascript".to_string(),

					"jsx" => "text/javascript-jsx".to_string(),

					"mjs" => "text/javascript".to_string(),

					"cjs" => "text/javascript".to_string(),

					"json" => "application/json".to_string(),

					"jsonc" => "application/json+comments".to_string(),

					"toml" => "text/x-toml".to_string(),

					"yaml" | "yml" => "text/x-yaml".to_string(),

					"md" => "text/markdown".to_string(),

					"mdx" => "text/markdown-jsx".to_string(),

					"txt" => "text/plain".to_string(),

					"html" | "htm" => "text/html".to_string(),

					"css" => "text/css".to_string(),

					"scss" => "text/x-scss".to_string(),

					"sass" => "text/x-sass".to_string(),

					"less" => "text/x-less".to_string(),

					"xml" => "application/xml".to_string(),

					"py" => "text/x-python".to_string(),

					"java" => "text/x-java".to_string(),

					"go" => "text/x-go".to_string(),

					"sh" => "text/x-shellscript".to_string(),

					"bash" => "text/x-shellscript".to_string(),

					"zsh" => "text/x-shellscript".to_string(),

					"fish" => "text/x-shellscript".to_string(),

					"rb" => "text/x-ruby".to_string(),

					"php" => "text/x-php".to_string(),

					"swift" => "text/x-swift".to_string(),

					"kt" | "kts" => "text/x-kotlin".to_string(),

					"scala" => "text/x-scala".to_string(),

					"cs" => "text/x-csharp".to_string(),

					"vb" => "text/x-vbnet".to_string(),

					"f#" => "text/x-fsharp".to_string(),

					"r" => "text/x-r".to_string(),

					"lua" => "text/x-lua".to_string(),

					"pl" => "text/x-perl".to_string(),

					"ps1" => "text/x-powershell".to_string(),

					"sql" => "text/x-sql".to_string(),

					"graphql" | "gql" => "application/graphql".to_string(),

					"graphqls" => "application/graphql".to_string(),

					"proto" => "text/x-protobuf".to_string(),

					"wasm" => "application/wasm".to_string(),

					"wat" => "text/x-wat".to_string(),

					"lock" => "application/json".to_string(),

					"graphqlconfig" => "application/json".to_string(),

					"graphqlrc" => "application/json".to_string(),

					"graphqlconfig.yaml" | "graphqlrc.yaml" => "text/x-yaml".to_string(),

					"graphqlrc.yml" => "text/x-yaml".to_string(),

					"graphqlconfig.json" | "graphqlrc.json" => "application/json".to_string(),

					"graphqlconfig.js" | "graphqlrc.js" => "text/javascript".to_string(),

					"graphqlconfig.ts" | "graphqlrc.ts" => "text/x-typescript".to_string(),

					"graphqlconfig.toml" | "graphqlrc.toml" => "text/x-toml".to_string(),
				},

				Fallback: DetectMIMETypeFromContent(content),
			}
		},

		None => {
			// No extension, try content-based detection
			DetectMIMETypeFromContent(content)
		},
	}
}

/// Guess a MIME type from the first bytes of `content`.
fn DetectMIMETypeFromContent(content:&[u8]) -> String {

	if content.is_empty() {
		return "application/octet-stream".to_string();
	}

	if content.starts_with(b"{") || content.starts_with(b"[") {
		"application/json".to_string()
	} else if content.starts_with(b"#!") {
		"text/x-shellscript".to_string()
	} else if content.starts_with(b"<?xml") {
		"application/xml".to_string()
	} else if content.starts_with(b"<!DOCTYPE") || content.starts_with(b"<html")

	{
		"text/html".to_string()
	} else if content.starts_with(b"---") {
		"text/x-yaml".to_string()
	} else if content.is_ascii()

		&& !content.windows(4).any(|w| w.starts_with(&[0u8]))

	{
		"text/plain".to_string()
	} else {
		"application/octet-stream".to_string()
	}
}

/// Return a language name from the file extension, or from the shebang when
/// the path has no extension.
pub fn DetectLanguage(file_path:&PathBuf) -> Option<String> {

	match file_path.extension() {
		Some(Extension) => {
			let lang = Compositional::Lookup! {
				Match: Extension.to_string_lossy().to_lowercase().as_str(),

				Rows: {
					"rs" => "rust",

					"ts" | "tsx" => "typescript",

					"js" | "jsx" | "mjs" | "cjs" => "javascript",

					"json" | "jsonc" | "graphqlconfig" | "graphqlrc" | "lock" => "json",

					"toml" | "graphqlconfig.toml" | "graphqlrc.toml" => "toml",

					"yaml" | "yml" | "graphqlconfig.yaml" | "graphqlrc.yaml" | "graphqlrc.yml" => "yaml",

					"md" | "mdx" => "markdown",

					"txt" => "plaintext",

					"html" | "htm" => "html",

					"css" => "css",

					"scss" => "scss",

					"sass" => "sass",

					"less" => "less",

					"xml" => "xml",

					"py" => "python",

					"java" => "java",

					"go" => "go",

					"sh" | "bash" => "shellscript",

					"zsh" => "shellscript",

					"fish" => "fish",

					"rb" => "ruby",

					"php" => "php",

					"swift" => "swift",

					"kt" | "kts" => "kotlin",

					"scala" => "scala",

					"cpp" | "cc" | "cxx" | "hpp" | "hxx" => "cpp",

					"c" | "h" => "c",

					"cs" => "csharp",

					"vb" => "vb",

					"f#" | "fs" | "fsi" | "fsx" => "fsharp",

					"r" | "rmd" => "r",

					"jl" => "julia",

					"lua" => "lua",

					"pl" => "perl",

					"ps1" | "psm1" | "psd1" => "powershell",

					"sql" => "sql",

					"graphql" | "gql" | "graphqls" => "graphql",

					"proto" => "protobuf",

					"wasm" => "wasm",

					"wat" => "wat",

					"clj" | "cljs" | "cljc" | "edn" => "clojure",

					"hs" | "lhs" => "haskell",

					"erl" | "hrl" => "erlang",

					"ex" | "exs" => "elixir",

					"dart" => "dart",

					"nim" => "nim",

					"v" => "v",

					"zig" => "zig",

					"odin" => "odin",

					"mojo" => "mojo",
				},

				Fallback: return None,
			};

			return Some(lang.to_string());
		},

		None => {},
	}

	// Try to detect from shebang
	Compositional::Ladder! {
		Miss: return None,

		Steps: {
			content = Result: std::fs::read_to_string(file_path),

			first_line = Option: content.lines().next(),
		},

		Then: {
			if first_line.starts_with("#!") {
				let shebang_path =
					first_line.split_whitespace().nth(1).unwrap_or("");

				let lang = Compositional::Lookup! {
					Match: shebang_path.rsplit('/').next().unwrap_or(""),

					Rows: {
						"bash" => "shellscript",

						"sh" => "shellscript",

						"zsh" => "shellscript",

						"fish" => "fish",

						"python" | "python2" | "python3" => "python",

						"node" => "javascript",

						"ruby" => "ruby",

						"perl" => "perl",

						"php" => "php",

						"lua" => "lua",

						"r" | "Rscript" => "r",

						"julia" => "julia",

						"rust" | "rustc" => "rust",

						"go" => "go",

						"java" => "java",

						"scala" | "scalac" => "scala",

						"kotlin" | "kotlinc" => "kotlin",

						"swift" => "swift",
					},

					Fallback: return None,
				};

				return Some(lang.to_string());
			}
		},
	}

	None
}

/// Split `content` on characters other than alphanumerics and `_`,
/// lowercasing each non-empty token.
pub fn TokenizeContent(content:&str) -> Vec<String> {

	let mut tokens = Vec::new();

	let mut current_token = String::new();

	let mut in_token = false;

	for c in content.chars() {
		if c.is_alphanumeric() || c == '_' {
			current_token.push(c);

			in_token = true;
		} else if in_token {
			// End of token
			tokens.push(current_token.to_lowercase());

			current_token.clear();

			in_token = false;
		}
	}

	// Don't forget the last token
	if in_token {
		tokens.push(current_token.to_lowercase());
	}

	tokens
}

/// Remove NUL and control characters from `content`.
pub fn SanitizeContent(content:&str) -> String {

	content.chars().filter(|c| *c != '\0' && !c.is_control()).collect()
}

/// Convert bytes to a UTF-8 string.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when `content` is not valid UTF-8.
pub fn ContentToString(content:&[u8]) -> Result<String> {

	String::from_utf8(content.to_vec()).map_err(|e| {
		crate::AirError::FileSystem(format!("Invalid UTF-8 content: {}", e))
	})
}

/// Return whether the first 8000 bytes contain more than ten NUL bytes or
/// have a text-byte ratio below 0.7.
pub fn IsBinaryContent(content:&[u8]) -> bool {

	const MaxNullBytes:usize = 10;

	const BinaryScanLimit:usize = 8000;

	let scan_length = content.len().min(BinaryScanLimit);

	let null_count = content[..scan_length].iter().filter(|&&b| b == 0).count();

	if null_count > MaxNullBytes {
		return true;
	}

	// Check for high ratio of non-text bytes in first chunk
	let scan_bytes = &content[..scan_length];

	let text_ratio = scan_bytes
		.iter()
		.filter(|&&b| {
			b.is_ascii_graphic() || b.is_ascii_whitespace() || b >= 0x80
		})
		.count() as f64
		/ scan_length as f64;

	text_ratio < 0.7
}

/// Count lines with `str::lines`, returning 0 for empty content.
pub fn GetLineCount(content:&str) -> u32 {

	if content.is_empty() {
		return 0;
	}

	content.lines().count() as u32
}

/// Count Unicode scalar values in `content`.
pub fn GetCharCount(content:&str) -> usize { content.chars().count() }

/// Keep the first `max_chars` Unicode scalar values of `content`.
pub fn TruncateContent(content:&str, max_chars:usize) -> String {

	let chars:Vec<char> = content.chars().take(max_chars).collect();

	chars.into_iter().collect()
}
