/// One symbol's file, line and full record, used in the symbol index.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractSymbolLocation {
	/// File containing the symbol.
	pub file_path:PathBuf,

	/// Line number of the symbol.
	pub line:u32,

	/// Symbol information.
	pub symbol:SymbolInfo,
}

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::SymbolInfo::ContractSymbolInfo as SymbolInfo;
