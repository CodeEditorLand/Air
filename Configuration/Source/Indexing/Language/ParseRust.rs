//! # LibraryAir::Indexing::Language::ParseRust: Rust symbol extraction
//!
//! ## Contract
//!
//! - `ExtractRustSymbols(<Content>, <FilePath>) -> Vec<SymbolInfo>`: scans
//!   lines, skipping comment lines, and records a symbol for each line that
//!   begins with `struct `, `impl `, `fn `, `mod `, `enum `, `trait `, `type `,
//!   `const ` (without `=`) or `static `, with 1-based line, keyword column and
//!   kind.
//! - `IsRustStruct`, `IsRustFunction`, `IsRustImpl`: keyword checks after
//!   stripping one visibility or `unsafe` prefix.
//! - `ExtractVisibilityModifier(<Line>) -> Option<&str>`: returns the
//!   visibility prefix when the line starts with one.
//!
//! ## Limits
//!
//! - Line-based: it parses no nested items and does not match declarations that
//!   begin with a visibility or `async` prefix (for example `pub struct`), and
//!   it never fails: an unmatched line yields no symbol.
//! - `const` is recorded only when the line has no `=`.

use std::path::PathBuf;

use crate::Indexing::State::CreateState::{SymbolInfo, SymbolKind};

/// Record one symbol per matching line of Rust source, skipping comment
/// lines.
pub fn ExtractRustSymbols(content:&str, file_path:&PathBuf) -> Vec<SymbolInfo> {

	let mut symbols = Vec::new();

	let lines:Vec<&str> = content.lines().collect();

	for (line_idx, line) in lines.iter().enumerate() {
		let line_content = line.trim();

		// Check for comments and skip them
		if line_content.starts_with("//")

			|| line_content.starts_with("/*")

			|| line_content.starts_with("*")

		{
			continue;
		}

		// Extract symbols from this line
		symbols.extend(ExtractRustSymbolsFromLine(
			line_content,

			line_idx as u32 + 1,

			line,

			file_path,
		));
	}

	symbols
}

/// Extract the struct, impl, function, module, enum, trait, type, const and
/// static symbols declared on one line.
fn ExtractRustSymbolsFromLine(
	line_content:&str,

	line_num:u32,

	line:&str,

	file_path:&PathBuf,
) -> Vec<SymbolInfo> {

	let mut symbols = Vec::new();

	// Struct
	match line_content.strip_prefix("struct ") {
		Some(rest) => {
			let name = rest
				.split_whitespace()
				.next()
				.unwrap_or("")
				.trim_end_matches('{');

			if !name.is_empty() {
				match line.find("struct") {
					Some(col) => {
						symbols.push(SymbolInfo {
							column:col as u32,
							full_path:format!(
								"{}::{}",

								file_path.display(),

								name
							),
							kind:SymbolKind::Struct,
							line:line_num,
							name:name.to_string(),
						});
					},

					None => {},
				}
			}
		},

		None => {},
	}

	// impl
	match line_content.strip_prefix("impl ") {
		Some(rest) => {
			let name = rest
				.split_whitespace()
				.next()
				.unwrap_or("")
				.trim_end_matches('{');

			if !name.is_empty() {
				match line.find("impl") {
					Some(col) => {
						symbols.push(SymbolInfo {
							column:col as u32,
							full_path:format!(
								"{}::{}::",

								file_path.display(),

								name
							),
							kind:SymbolKind::Method,
							line:line_num,
							name:name.to_string(),
						});
					},

					None => {},
				}
			}
		},

		None => {},
	}

	// Function
	match line_content.strip_prefix("fn ") {
		Some(rest) => {
			let name = rest
				.split(|c| c == '(' || c == '<' || c == ':')
				.next()
				.unwrap_or("")
				.trim();

			if !name.is_empty() {
				match line.find("fn") {
					Some(col) => {
						symbols.push(SymbolInfo {
							column:col as u32,
							full_path:format!(
								"{}::{}",

								file_path.display(),

								name
							),
							kind:SymbolKind::Function,
							line:line_num,
							name:name.to_string(),
						});
					},

					None => {},
				}
			}
		},

		None => {},
	}

	// Module
	match line_content.strip_prefix("mod ") {
		Some(rest) => {
			let name = rest
				.split_whitespace()
				.next()
				.unwrap_or("")
				.trim_end_matches('{');

			if !name.is_empty() {
				match line.find("mod") {
					Some(col) => {
						symbols.push(SymbolInfo {
							column:col as u32,
							full_path:format!(
								"{}::{}::",

								file_path.display(),

								name
							),
							kind:SymbolKind::Module,
							line:line_num,
							name:name.to_string(),
						});
					},

					None => {},
				}
			}
		},

		None => {},
	}

	// Enum
	match line_content.strip_prefix("enum ") {
		Some(rest) => {
			let name = rest
				.split_whitespace()
				.next()
				.unwrap_or("")
				.trim_end_matches('{');

			if !name.is_empty() {
				match line.find("enum") {
					Some(col) => {
						symbols.push(SymbolInfo {
							column:col as u32,
							full_path:format!(
								"{}::{}",

								file_path.display(),

								name
							),
							kind:SymbolKind::Enum,
							line:line_num,
							name:name.to_string(),
						});
					},

					None => {},
				}
			}
		},

		None => {},
	}

	// Trait
	match line_content.strip_prefix("trait ") {
		Some(rest) => {
			let name = rest
				.split_whitespace()
				.next()
				.unwrap_or("")
				.trim_end_matches('{');

			if !name.is_empty() {
				match line.find("trait") {
					Some(col) => {
						symbols.push(SymbolInfo {
							column:col as u32,
							full_path:format!(
								"{}::{}",

								file_path.display(),

								name
							),
							kind:SymbolKind::Interface,
							line:line_num,
							name:name.to_string(),
						});
					},

					None => {},
				}
			}
		},

		None => {},
	}

	// Type alias
	match line_content.strip_prefix("type ") {
		Some(rest) => {
			let name = rest
				.split('=')
				.next()
				.unwrap_or("")
				.trim()
				.trim_end_matches(';');

			if !name.is_empty() {
				match line.find("type") {
					Some(col) => {
						symbols.push(SymbolInfo {
							column:col as u32,
							full_path:format!(
								"{}::{}",

								file_path.display(),

								name
							),
							kind:SymbolKind::TypeParameter,
							line:line_num,
							name:name.to_string(),
						});
					},

					None => {},
				}
			}
		},

		None => {},
	}

	// Const
	if line_content.starts_with("const ") && !line_content.contains('=') {
		match line_content.strip_prefix("const ") {
			Some(rest) => {
				let name = rest
					.split(|c| c == ':' || c == '=')
					.next()
					.unwrap_or("")
					.trim();

				if !name.is_empty() {
					match line.find("const") {
						Some(col) => {
							symbols.push(SymbolInfo {
								column:col as u32,
								full_path:format!(
									"{}::{}",

									file_path.display(),

									name
								),
								kind:SymbolKind::Constant,
								line:line_num,
								name:name.to_string(),
							});
						},

						None => {},
					}
				}
			},

			None => {},
		}
	}

	// Static
	if line_content.starts_with("static ") {
		match line_content.strip_prefix("static ") {
			Some(rest) => {
				let name = rest
					.split(|c| c == ':' || c == '=')
					.next()
					.unwrap_or("")
					.trim();

				if !name.is_empty() {
					match line.find("static") {
						Some(col) => {
							symbols.push(SymbolInfo {
								column:col as u32,
								full_path:format!(
									"{}::{}",

									file_path.display(),

									name
								),
								kind:SymbolKind::Variable,
								line:line_num,
								name:name.to_string(),
							});
						},

						None => {},
					}
				}
			},

			None => {},
		}
	}

	symbols
}

/// Return whether the line, after stripping one `pub `, `unsafe ` or
/// `pub(crate) ` prefix, begins with `struct `.
pub fn IsRustStruct(line:&str) -> bool {

	let trimmed = line.trim();

	let after_keywords = trimmed
		.strip_prefix("pub ")
		.or_else(|| trimmed.strip_prefix("unsafe "))
		.or_else(|| trimmed.strip_prefix("pub(crate) "))
		.unwrap_or(trimmed);

	after_keywords.starts_with("struct ")
}

/// Return whether the line, after stripping one `pub `, `pub(crate) `,
/// `unsafe ` or `async ` prefix, begins with `fn `.
pub fn IsRustFunction(line:&str) -> bool {

	let trimmed = line.trim();

	let after_keywords = trimmed
		.strip_prefix("pub ")
		.or_else(|| trimmed.strip_prefix("pub(crate) "))
		.or_else(|| trimmed.strip_prefix("unsafe "))
		.or_else(|| trimmed.strip_prefix("async "))
		.unwrap_or(trimmed);

	after_keywords.starts_with("fn ")
}

/// Return whether the line, after stripping one `pub ` or `unsafe ` prefix,
/// begins with `impl `.
pub fn IsRustImpl(line:&str) -> bool {

	// Handle variations: impl, pub impl, unsafe impl
	let trimmed = line.trim();

	let after_keywords = trimmed
		.strip_prefix("pub ")
		.or_else(|| trimmed.strip_prefix("unsafe "))
		.unwrap_or(trimmed);

	after_keywords.starts_with("impl ")
}

/// Return the visibility prefix (`pub`, `pub(crate)`, `pub(super)` or
/// `pub(in <path>)`) when the line starts with one.
pub fn ExtractVisibilityModifier(line:&str) -> Option<&str> {

	let trimmed = line.trim();

	if trimmed.starts_with("pub ") {
		Some("pub")
	} else if trimmed.starts_with("pub(crate) ") {
		Some("pub(crate)")
	} else if trimmed.starts_with("pub(super) ") {
		Some("pub(super)")
	} else if trimmed.starts_with("pub(in ") {
		// Extract the path part
		let rest = trimmed.strip_prefix("pub(in ").unwrap_or("");

		let path = rest.split(')').next().unwrap_or("");

		if !path.is_empty() {
			Some(&trimmed[0..trimmed.find(')').unwrap_or(trimmed.len()) + 1])
		} else {
			None
		}
	} else {
		None
	}
}
