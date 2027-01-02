//! # LibraryAir::Indexing::State::UpdateState::Update::NeedsUpdate: return whether the absolute age of `last_updated` is at least `max_age_minutes`

/// Return whether the absolute age of `last_updated` is at least
/// `max_age_minutes`.
pub fn Fn(index: &FileIndex, max_age_minutes: u64) -> bool {
	((chrono::Utc::now() - index.Body.last_updated).num_minutes().abs() as u64)
		>= max_age_minutes
}

use std::path::PathBuf;

use crate::{
	AirError,
	Indexing::State::CreateState::Contract::{
		FileIndex::{
			ContractFileIndex as FileIndexBody,
			FileIndexRow as FileIndex,
		},
		FileMetadata::{
			ContractFileMetadata as FileMetadataBody,
			FileMetadataRow as FileMetadata,
		},
		SymbolInfo::{
			ContractSymbolInfo as SymbolInfoBody,
			SymbolInfoRow as SymbolInfo,
		},
		SymbolLocation::{
			ContractSymbolLocation as SymbolLocationBody,
			SymbolLocationRow as SymbolLocation,
		},
	},
	Result,
};
