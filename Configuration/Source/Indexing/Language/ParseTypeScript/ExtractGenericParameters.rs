use std::path::PathBuf;
use crate::Indexing::State::CreateState::Contract::SymbolInfo::Struct as SymbolInfo;
use crate::Indexing::State::CreateState::Contract::SymbolKind::Enum as SymbolKind;

/// Split the text between the first `<` and the last `>` on commas,
/// returning the trimmed non-empty parts.
///
/// Returns an empty list when there is no `<`, no `>`, or when the last `>`
/// appears before the first `<` (malformed input) instead of slicing inverted
/// bounds.
pub fn Fn(line:&str) -> Vec<String> {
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
