//! # LibraryAir::Indexing::Language::ParseTypeScript::ExtractExportModifier: return `Some("export")` when the line starts with `export `, else `None`; every more specific `export ...` branch below is unreachable

/// Return `Some("export")` when the line starts with `export `, else
/// `None`; every more specific `export ...` branch below is unreachable.
pub fn Fn(line: &str) -> Option<&str> {
	let trimmed = line.trim();

	if trimmed.starts_with("export ") {
		Some("export")
	} else if trimmed.starts_with("export default ") {
		Some("export default")
	} else if trimmed.starts_with("export type ") {
		Some("export type")
	} else if trimmed.starts_with("export const ") {
		Some("export const")
	} else if trimmed.starts_with("export function ") {
		Some("export function")
	} else if trimmed.starts_with("export interface ") {
		Some("export interface")
	} else if trimmed.starts_with("export class ") {
		Some("export class")
	} else {
		None
	}
}

use std::path::PathBuf;

use crate::Indexing::State::CreateState::Contract::{
	SymbolInfo::{
		ContractSymbolInfo as SymbolInfoBody,
		SymbolInfoRow as SymbolInfo,
	},
	SymbolKind::ContractSymbolKind as SymbolKind,
};
