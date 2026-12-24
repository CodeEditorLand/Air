/// Build a `SymbolLocation` from its fields.
pub fn Fn(
	file_path:PathBuf,

	line:u32,

	symbol:SymbolInfo,
) -> SymbolLocation {
	SymbolLocation { file_path, line, symbol }
}

use std::path::PathBuf;

use super::super::Contract::SymbolInfo::Struct as SymbolInfo;
use super::super::Contract::SymbolLocation::Struct as SymbolLocation;
