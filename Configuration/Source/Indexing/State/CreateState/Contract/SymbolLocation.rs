//! # LibraryAir::Indexing::State::CreateState::Contract::SymbolLocation: one symbol's file, line and full record, used in the symbol index

/// One symbol's file, line and full record, used in the symbol index.
#[derive(Debug, Clone)]
pub struct ContractSymbolLocation {
	/// File containing the symbol.
	pub file_path: PathBuf,

	/// Line number of the symbol.
	pub line: u32,

	/// Symbol information.
	pub symbol: SymbolInfo,
}

/// Validates one symbol location row body.
fn Validate_SymbolLocation(
	Body: &ContractSymbolLocation,
) -> Result<(), String> {
	if Body.file_path.as_os_str().is_empty() {
		return Err(String::from(
			"AirIndexingSymbolLocation needs a non-empty file_path",
		));
	}

	if Body.line == 0 {
		return Err(String::from(
			"AirIndexingSymbolLocation needs a 1-based line",
		));
	}

	Body.symbol.Validate()?;

	Ok(())
}

// Kind subject for one symbol location row.
Common::Define_Notice_Kind!(
	SymbolLocationKind,
	"AirIndexingSymbolLocation",
	ContractSymbolLocation,
	Columns = ["file_path", "line", "symbol"],
	Validate = Validate_SymbolLocation
);

/// Canonical Container row for one symbol location record.
pub type SymbolLocationRow = Common::Notice::Container<SymbolLocationKind>;

impl ContractSymbolLocation {
	/// Stable NoticeID for one symbol location row: file path, line and symbol
	/// NoticeID.
	pub fn Notice_ID(&self) -> String {
		format!(
			"AirIndexingSymbolLocation:{}:{}:{}",
			self.file_path.display(),
			self.line,
			self.symbol.NoticeID
		)
	}

	/// Converts this body into its canonical Container row.
	pub fn Into_Row(self) -> SymbolLocationRow {
		SymbolLocationRow::From_Body(self.Notice_ID(), self)
	}
}

use std::path::PathBuf;

use super::SymbolInfo::{
	ContractSymbolInfo as SymbolInfoBody,
	SymbolInfoRow as SymbolInfo,
};
