/// Symbol information extracted from files for the outline view and
/// go-to-symbol.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractSymbolInfo {
	/// Symbol name (function, class, variable, etc.).
	pub name:String,

	/// Symbol kind (function, class, struct, interface, etc.).
	pub kind:SymbolKind,

	/// 1-based line number where the symbol is defined.
	pub line:u32,

	/// Column of the symbol's keyword in the source line.
	pub column:u32,

	/// Fully qualified path built by the parser.
	pub full_path:String,
}

use serde::{Deserialize, Serialize};

use super::SymbolKind::ContractSymbolKind as SymbolKind;
