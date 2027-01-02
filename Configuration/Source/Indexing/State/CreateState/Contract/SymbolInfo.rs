//! # LibraryAir::Indexing::State::CreateState::Contract::SymbolInfo: symbol information extracted from files for the outline view and go-to-symbol

/// Symbol information extracted from files for the outline view and
/// go-to-symbol.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractSymbolInfo {
	/// Symbol name (function, class, variable, etc.).
	pub name: String,

	/// Symbol kind (function, class, struct, interface, etc.).
	pub kind: SymbolKind,

	/// 1-based line number where the symbol is defined.
	pub line: u32,

	/// Column of the symbol's keyword in the source line.
	pub column: u32,

	/// Fully qualified path built by the parser.
	pub full_path: String,
}

/// Validates one symbol info row body.
fn Validate_SymbolInfo(Body: &ContractSymbolInfo) -> Result<(), String> {
	if Body.name.trim().is_empty() {
		return Err(String::from(
			"AirIndexingSymbolInfo needs a non-empty name",
		));
	}

	if Body.line == 0 {
		return Err(String::from("AirIndexingSymbolInfo needs a 1-based line"));
	}

	if Body.full_path.trim().is_empty() {
		return Err(String::from(
			"AirIndexingSymbolInfo needs a non-empty full_path",
		));
	}

	Ok(())
}

// Kind subject for one symbol info row.
Common::Define_Notice_Kind!(
	SymbolInfoKind,
	"AirIndexingSymbolInfo",
	ContractSymbolInfo,
	Columns = ["name", "kind", "line", "column", "full_path"],
	Validate = Validate_SymbolInfo
);

/// Canonical Container row for one symbol info record.
pub type SymbolInfoRow = Common::Notice::Container<SymbolInfoKind>;

impl ContractSymbolInfo {
	/// Stable NoticeID for one symbol info row: its qualified path, name, line
	/// and column.
	pub fn Notice_ID(&self) -> String {
		format!(
			"AirIndexingSymbolInfo:{}:{}:{}:{}",
			self.full_path, self.name, self.line, self.column
		)
	}

	/// Converts this body into its canonical Container row.
	pub fn Into_Row(self) -> SymbolInfoRow {
		SymbolInfoRow::From_Body(self.Notice_ID(), self)
	}
}

use serde::{Deserialize, Serialize};

use super::SymbolKind::ContractSymbolKind as SymbolKind;
