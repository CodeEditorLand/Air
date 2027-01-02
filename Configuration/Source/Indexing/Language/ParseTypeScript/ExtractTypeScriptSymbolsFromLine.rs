//! # LibraryAir::Indexing::Language::ParseTypeScript::ExtractTypeScriptSymbolsFromLine: extract the class, interface, type, enum, function, arrow, const/let/var and namespace symbols declared on one line

/// Extract the class, interface, type, enum, function, arrow, const/let/var
/// and namespace symbols declared on one line.
pub fn Fn(
	line_content: &str,

	line_num: u32,

	line: &str,

	file_path: &PathBuf,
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
						symbols.push(
							SymbolInfoBody {
								column: col as u32,
								full_path: format!(
									"{}::{}",
									file_path.display(),
									name
								),
								kind: SymbolKind::Class,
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

	// Function declaration
	match line_content.strip_prefix("function ") {
		Some(rest) => {
			let name = rest.split('(').next().unwrap_or("").trim();

			if !name.is_empty() {
				// A name containing `=` is not a plain function declaration.
				if !name.contains("=") {
					match line.find("function") {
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
					symbols.push(
						SymbolInfoBody {
							column: col as u32,
							full_path: format!(
								"{}::{}",
								file_path.display(),
								func_name
							),
							kind: SymbolKind::Function,
							line: line_num,
							name: func_name.to_string(),
						}
						.Into_Row(),
					);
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
							symbols.push(
								SymbolInfoBody {
									column: col as u32,
									full_path: format!(
										"{}::{}",
										file_path.display(),
										name
									),
									kind,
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
						symbols.push(
							SymbolInfoBody {
								column: col as u32,
								full_path: format!(
									"{}::{}",
									file_path.display(),
									name
								),
								kind: SymbolKind::Namespace,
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
