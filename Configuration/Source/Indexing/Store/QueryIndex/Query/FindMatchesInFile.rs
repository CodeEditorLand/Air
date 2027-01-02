//! # LibraryAir::Indexing::Store::QueryIndex::Query::FindMatchesInFile: find matches in a single file with context

/// Find matches in a single file with context
pub async fn Fn(
	file_path: &PathBuf,

	query: &str,

	case_sensitive: bool,

	whole_word: bool,

	index: &FileIndex,
) -> Result<SearchResult> {
	let content = tokio::fs::read_to_string(file_path).await.map_err(|e| {
		AirError::FileSystem(format!("Failed to read file: {}", e))
	})?;

	let metadata = index.Body.files.get(file_path).ok_or_else(|| {
		AirError::Internal("File metadata not found in index".to_string())
	})?;

	let matches =
		FindMatchesWithContext(&content, query, case_sensitive, whole_word);

	let relevance = CalculateRelevance(&matches, metadata);

	Ok(SearchResultBody {
		file_name: A!(file_path.file_name() |> Default |> Lossy),
		language: metadata.Body.language.clone(),
		matches,
		path: A!(file_path |> Lossy),
		relevance,
	}
	.Into_Row())
}

use std::path::PathBuf;

use regex::Regex;

use crate::{
	AirError,
	Indexing::{
		State::CreateState::Contract::{
			FileIndex::{
				ContractFileIndex as FileIndexBody,
				FileIndexRow as FileIndex,
			},
			FileMetadata::{
				ContractFileMetadata as FileMetadataBody,
				FileMetadataRow as FileMetadata,
			},
		},
		Store::QueryIndex::{
			Find::CalculateRelevance::Fn as CalculateRelevance,
			Max::SearchResult::{
				MaxSearchResult as SearchResultBody,
				SearchResultRow as SearchResult,
			},
			Query::FindMatchesWithContext::Fn as FindMatchesWithContext,
		},
	},
	Result,
	dev_log,
};
