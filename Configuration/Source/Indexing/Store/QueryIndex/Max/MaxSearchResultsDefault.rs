//! # LibraryAir::Indexing::Store::QueryIndex::Max::MaxSearchResultsDefault: default number of search results per page when `max_results` is 0

/// Default number of search results per page when `max_results` is 0.
pub const Const: u32 = 100;

use std::path::PathBuf;

use regex::Regex;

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
	},
	Result,
	dev_log,
};
