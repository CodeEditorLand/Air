/// Build a `SymbolInfo` from its fields without validation.
pub fn Fn(
	name:String,

	kind:SymbolKind,

	line:u32,

	column:u32,

	full_path:String,
) -> SymbolInfo {
	SymbolInfo { column, full_path, kind, line, name }
}

use super::super::Contract::{
	SymbolInfo::ContractSymbolInfo as SymbolInfo,
	SymbolKind::ContractSymbolKind as SymbolKind,
};
