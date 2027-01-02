//! # LibraryAir::Indexing::Language::ParseRust::ExtractRustSymbolsFromLine: extract the struct, impl, function, module, enum, trait, type, const and static symbols declared on one line

/// Extract the struct, impl, function, module, enum, trait, type, const and
/// static symbols declared on one line.
pub fn Fn(
	line_content: &str,

	line_num: u32,

	line: &str,

	file_path: &PathBuf,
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
						symbols.push(
							SymbolInfoBody {
								column: col as u32,
								full_path: format!(
									"{}::{}",
									file_path.display(),
									name
								),
								kind: SymbolKind::Struct,
								line: line_num,
								name: name.to_string(),
							}
							.Into_Row(),
						);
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
						symbols.push(
							SymbolInfoBody {
								column: col as u32,
								full_path: format!(
									"{}::{}::",
									file_path.display(),
									name
								),
								kind: SymbolKind::Method,
								line: line_num,
								name: name.to_string(),
							}
							.Into_Row(),
						);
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
						symbols.push(
							SymbolInfoBody {
								column: col as u32,
								full_path: format!(
									"{}::{}",
									file_path.display(),
									name
								),
								kind: SymbolKind::Function,
								line: line_num,
								name: name.to_string(),
							}
							.Into_Row(),
						);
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
						symbols.push(
							SymbolInfoBody {
								column: col as u32,
								full_path: format!(
									"{}::{}::",
									file_path.display(),
									name
								),
								kind: SymbolKind::Module,
								line: line_num,
								name: name.to_string(),
							}
							.Into_Row(),
						);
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
						symbols.push(
							SymbolInfoBody {
								column: col as u32,
								full_path: format!(
									"{}::{}",
									file_path.display(),
									name
								),
								kind: SymbolKind::Enum,
								line: line_num,
								name: name.to_string(),
							}
							.Into_Row(),
						);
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
						symbols.push(
							SymbolInfoBody {
								column: col as u32,
								full_path: format!(
									"{}::{}",
									file_path.display(),
									name
								),
								kind: SymbolKind::Interface,
								line: line_num,
								name: name.to_string(),
							}
							.Into_Row(),
						);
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
						symbols.push(
							SymbolInfoBody {
								column: col as u32,
								full_path: format!(
									"{}::{}",
									file_path.display(),
									name
								),
								kind: SymbolKind::TypeParameter,
								line: line_num,
								name: name.to_string(),
							}
							.Into_Row(),
						);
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
							symbols.push(
								SymbolInfoBody {
									column: col as u32,
									full_path: format!(
										"{}::{}",
										file_path.display(),
										name
									),
									kind: SymbolKind::Constant,
									line: line_num,
									name: name.to_string(),
								}
								.Into_Row(),
							);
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
							symbols.push(
								SymbolInfoBody {
									column: col as u32,
									full_path: format!(
										"{}::{}",
										file_path.display(),
										name
									),
									kind: SymbolKind::Variable,
									line: line_num,
									name: name.to_string(),
								}
								.Into_Row(),
							);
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

use std::path::PathBuf;

use crate::Indexing::State::CreateState::Contract::{
	SymbolInfo::{
		ContractSymbolInfo as SymbolInfoBody,
		SymbolInfoRow as SymbolInfo,
	},
	SymbolKind::ContractSymbolKind as SymbolKind,
};
