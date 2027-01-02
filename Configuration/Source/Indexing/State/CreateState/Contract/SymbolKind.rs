//! # LibraryAir::Indexing::State::CreateState::Contract::SymbolKind: symbol kind using the VS Code `SymbolKind` numbering 0-25

/// Symbol kind using the VS Code `SymbolKind` numbering 0-25.
#[derive(
	Debug, Clone, Serialize, Deserialize, Hash, Eq, PartialEq, Ord, PartialOrd,
)]
pub enum ContractSymbolKind {
	/// File symbol kind (0).
	File = 0,

	/// Module symbol kind (1).
	Module = 1,

	/// Namespace symbol kind (2).
	Namespace = 2,

	/// Package symbol kind (3).
	Package = 3,

	/// Class symbol kind (4).
	Class = 4,

	/// Method symbol kind (5).
	Method = 5,

	/// Property symbol kind (6).
	Property = 6,

	/// Field symbol kind (7).
	Field = 7,

	/// Constructor symbol kind (8).
	Constructor = 8,

	/// Enum symbol kind (9).
	Enum = 9,

	/// Interface symbol kind (10).
	Interface = 10,

	/// Function symbol kind (11).
	Function = 11,

	/// Variable symbol kind (12).
	Variable = 12,

	/// Constant symbol kind (13).
	Constant = 13,

	/// String symbol kind (14).
	String = 14,

	/// Number symbol kind (15).
	Number = 15,

	/// Boolean symbol kind (16).
	Boolean = 16,

	/// Array symbol kind (17).
	Array = 17,

	/// Object symbol kind (18).
	Object = 18,

	/// Key symbol kind (19).
	Key = 19,

	/// Null symbol kind (20).
	Null = 20,

	/// Enum member symbol kind (21).
	EnumMember = 21,

	/// Struct symbol kind (22).
	Struct = 22,

	/// Event symbol kind (23).
	Event = 23,

	/// Operator symbol kind (24).
	Operator = 24,

	/// Type parameter symbol kind (25).
	TypeParameter = 25,
}

use serde::{Deserialize, Serialize};
