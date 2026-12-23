//! # LibraryAir::Indexing::Language::ParseTypeScript: TS/JS symbol extraction
//!
//! ## Contract
//!
//! - `ExtractTypeScriptSymbols(<Content>, <FilePath>) -> Vec<SymbolInfo>`:
//!   scans lines, skipping comment lines, and records a symbol for lines
//!   beginning with `class `, `interface `, `type `, `enum `, `function `,
//!   `const `, `let `, `var ` or `namespace `, and for any line containing
//!   `=>`, with 1-based line, keyword or arrow column and kind.
//! - `IsTypeScriptClass`, `IsTypeScriptInterface`, `IsTypeScriptFunction`:
//!   keyword checks after stripping one `export `, `default `, `declare ` or
//!   `async ` prefix; the class check rejects lines containing ` extends `.
//! - `ExtractExportModifier(<Line>) -> Option<&str>`: returns `Some("export")`
//!   when the line starts with `export `.
//! - `ExtractTypeAnnotation(<Line>) -> Option<String>`: returns the trimmed
//!   text after the first `:` up to the first `=`, `{`, `;` or `,`.
//! - `ExtractGenericParameters(<Line>) -> Vec<String>`: splits the text between
//!   the first `<` and the last `>` on commas; returns an empty list for
//!   malformed input (no pair, or the last `>` before the first `<`).
//!
//! ## Limits
//!
//! - Line-based: it parses no nested declarations, and extraction does not
//!   strip `export`/`declare` prefixes, so an exported declaration is not
//!   matched by `ExtractTypeScriptSymbols`.
//! - The arrow branch can record a name such as `const f` and can duplicate the
//!   symbol the `const`/`let`/`var` branch records for the same line.
//! - `ExtractExportModifier` tests `export ` first, so every exported line
//!   returns `Some("export")` and the `export default`/`export type`/etc.
//!   branches are unreachable.

use std::path::PathBuf;

use crate::Indexing::State::CreateState::{SymbolInfo, SymbolKind};

/// Record one symbol per matching line of TypeScript/JavaScript source,
/// skipping comment lines.
pub fn ExtractTypeScriptSymbols(
	content:&str,

	file_path:&PathBuf,
) -> Vec<SymbolInfo> {
	let mut symbols = Vec::new();

	let lines:Vec<&str> = content.lines().collect();

	for (line_idx, line) in lines.iter().enumerate() {
		let line_content = line.trim();

		// Skip comments
		if line_content.starts_with("//")
			|| line_content.starts_with("/*")
			|| line_content.starts_with("*")
		{
			continue;
		}

		// Extract symbols from this line
		symbols.extend(ExtractTypeScriptSymbolsFromLine(
			line_content,
			line_idx as u32 + 1,
			line,
			file_path,
		));
	}

	symbols
}

/// Extract the class, interface, type, enum, function, arrow, const/let/var
/// and namespace symbols declared on one line.
fn ExtractTypeScriptSymbolsFromLine(
	line_content:&str,

	line_num:u32,

	line:&str,

	file_path:&PathBuf,
) -> Vec<SymbolInfo> {
	let mut symbols = Vec::new();

	// Class
	match line_content.strip_prefix("class ") {
		Some(rest) => {
			let name = rest
				.split(|c| c == '{' || c == '<' || c == ' ')
				.next()
				.unwrap_or("")
				.trim();

			if !name.is_empty() {
				match line.find("class") {
					Some(col) => {
						symbols.push(SymbolInfo {
							column:col as u32,
							full_path:format!(
								"{}::{}",
								file_path.display(),
								name
							),
							kind:SymbolKind::Class,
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

	// Interface
	match line_content.strip_prefix("interface ") {
		Some(rest) => {
			let name = rest
				.split(|c| c == '{' || c == '<' || c == ' ')
				.next()
				.unwrap_or("")
				.trim();

			if !name.is_empty() {
				match line.find("interface") {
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

	// Type
	match line_content.strip_prefix("type ") {
		Some(rest) => {
			// Handle type aliases which may end with = or {
			let name = rest
				.split(|c| c == '=' || c == '{' || c == ';')
				.next()
				.unwrap_or("")
				.trim();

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

	// Enum
	match line_content.strip_prefix("enum ") {
		Some(rest) => {
			let name = rest
				.split(|c| c == '{' || c == ';')
				.next()
				.unwrap_or("")
				.trim();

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

	// Function declaration
	match line_content.strip_prefix("function ") {
		Some(rest) => {
			let name = rest.split('(').next().unwrap_or("").trim();

			if !name.is_empty() {
				// A name containing `=` is not a plain function declaration.
				if !name.contains("=") {
					match line.find("function") {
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
			}
		},

		None => {},
	}

	// Arrow function
	if line_content.contains("=>") {
		match line.find("=>") {
			Some(col) => {
				let before_arrow = &line[..col];

				// Try to extract function name
				let name_part =
					before_arrow.split('=').next().unwrap_or("").trim();

				let func_name =
					if name_part.contains("(") || name_part.contains("<") {
						let mut parts = name_part
							.split(|c| c == '(' || c == '<' || c == ':');

						parts.next().unwrap_or("").trim()
					} else {
						name_part
					};

				// Filter out keywords and non-names
				if !func_name.is_empty()
					&& func_name != "const"
					&& func_name != "let"
					&& func_name != "var"
				{
					symbols.push(SymbolInfo {
						column:col as u32,
						full_path:format!(
							"{}::{}",
							file_path.display(),
							func_name
						),
						kind:SymbolKind::Function,
						line:line_num,
						name:func_name.to_string(),
					});
				}
			},

			None => {},
		}
	}

	// Const/let/var declarations
	for kw in &["const ", "let ", "var "] {
		match line_content.strip_prefix(kw) {
			Some(rest) => {
				let name = rest
					.split(|c| c == '=' || c == ':' || c == ';')
					.next()
					.unwrap_or("")
					.trim();

				// Unused flag: its operands test for `=>` and `function` but it
				// is never read.
				let _is_function_assignment = !line_content.contains("=>")
					&& !line_content.contains("function")
					&& (line_content.contains("=>")
						|| rest.to_lowercase().contains("function"));

				if !name.is_empty() {
					// Determine if it's a constant or variable
					let kind = if line_content.starts_with("const ") {
						SymbolKind::Constant
					} else {
						SymbolKind::Variable
					};

					match line.find(kw) {
						Some(col) => {
							symbols.push(SymbolInfo {
								column:col as u32,
								full_path:format!(
									"{}::{}",
									file_path.display(),
									name
								),
								kind,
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

	// Namespace
	match line_content.strip_prefix("namespace ") {
		Some(rest) => {
			let name = rest
				.split(|c| c == '{' || c == ';')
				.next()
				.unwrap_or("")
				.trim();

			if !name.is_empty() {
				match line.find("namespace") {
					Some(col) => {
						symbols.push(SymbolInfo {
							column:col as u32,
							full_path:format!(
								"{}::{}",
								file_path.display(),
								name
							),
							kind:SymbolKind::Namespace,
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

	symbols
}

/// Return whether the line, after stripping one `export `, `default ` or
/// `declare ` prefix, begins with `class ` and does not contain
/// ` extends `.
pub fn IsTypeScriptClass(line:&str) -> bool {
	let trimmed = line.trim();

	let after_keywords = trimmed
		.strip_prefix("export ")
		.or_else(|| trimmed.strip_prefix("default "))
		.or_else(|| trimmed.strip_prefix("declare "))
		.unwrap_or(trimmed);

	after_keywords.starts_with("class ")
		&& !after_keywords.contains(" extends ")
}

/// Return whether the line, after stripping one `export `, `default ` or
/// `declare ` prefix, begins with `interface `.
pub fn IsTypeScriptInterface(line:&str) -> bool {
	let trimmed = line.trim();

	let after_keywords = trimmed
		.strip_prefix("export ")
		.or_else(|| trimmed.strip_prefix("default "))
		.or_else(|| trimmed.strip_prefix("declare "))
		.unwrap_or(trimmed);

	after_keywords.starts_with("interface ")
}

/// Return whether the line, after stripping one `export `, `default `,
/// `declare ` or `async ` prefix, begins with `function `.
pub fn IsTypeScriptFunction(line:&str) -> bool {
	let trimmed = line.trim();

	let after_keywords = trimmed
		.strip_prefix("export ")
		.or_else(|| trimmed.strip_prefix("default "))
		.or_else(|| trimmed.strip_prefix("declare "))
		.or_else(|| trimmed.strip_prefix("async "))
		.unwrap_or(trimmed);

	after_keywords.starts_with("function ")
}

/// Return `Some("export")` when the line starts with `export `, else
/// `None`; every more specific `export ...` branch below is unreachable.
pub fn ExtractExportModifier(line:&str) -> Option<&str> {
	let trimmed = line.trim();

	if trimmed.starts_with("export ") {
		Some("export")
	} else if trimmed.starts_with("export default ") {
		Some("export default")
	} else if trimmed.starts_with("export type ") {
		Some("export type")
	} else if trimmed.starts_with("export const ") {
		Some("export const")
	} else if trimmed.starts_with("export function ") {
		Some("export function")
	} else if trimmed.starts_with("export interface ") {
		Some("export interface")
	} else if trimmed.starts_with("export class ") {
		Some("export class")
	} else {
		None
	}
}

/// Return the trimmed text after the first `:` up to the first `=`, `{`,
/// `;` or `,`, or `None` when absent or empty.
pub fn ExtractTypeAnnotation(line:&str) -> Option<String> {
	match line.find(':') {
		Some(colon_idx) => {
			let rest = &line[colon_idx + 1..];

			// Find the end of the type annotation (before =, {, ; or ,).
			let end_idx = rest
				.find(|c| c == '=' || c == '{' || c == ';' || c == ',')
				.unwrap_or(rest.len());

			let type_str = rest[..end_idx].trim();

			if !type_str.is_empty() { Some(type_str.to_string()) } else { None }
		},

		None => None,
	}
}

/// Split the text between the first `<` and the last `>` on commas,
/// returning the trimmed non-empty parts.
///
/// Returns an empty list when there is no `<`, no `>`, or when the last `>`
/// appears before the first `<` (malformed input) instead of slicing inverted
/// bounds.
pub fn ExtractGenericParameters(line:&str) -> Vec<String> {
	let mut generics = Vec::new();

	match line.find('<') {
		Some(start) => {
			match line.rfind('>') {
				Some(end) if end > start => {
					let content = &line[start + 1..end];

					// Split by comma and trim
					for part in content.split(',') {
						let trimmed = part.trim();

						if !trimmed.is_empty() {
							generics.push(trimmed.to_string());
						}
					}
				},

				Some(_) => {},

				None => {},
			}
		},

		None => {},
	}

	generics
}
