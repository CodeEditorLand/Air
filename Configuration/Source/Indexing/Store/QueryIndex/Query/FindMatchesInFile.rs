use std::path::PathBuf;
use regex::Regex;
use crate::AirError;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Indexing::State::CreateState::Contract::FileMetadata::Struct as FileMetadata;
use crate::Result;
use crate::dev_log;
use crate::Indexing::Store::QueryIndex::Find::CalculateRelevance::Fn as CalculateRelevance;
use crate::Indexing::Store::QueryIndex::Query::FindMatchesWithContext::Fn as FindMatchesWithContext;
use crate::Indexing::Store::QueryIndex::Max::SearchResult::Struct as SearchResult;

/// Find matches in a single file with context
pub async fn Fn(
	file_path:&PathBuf,

	query:&str,

	case_sensitive:bool,

	whole_word:bool,

	index:&FileIndex,
) -> Result<SearchResult> {
	let content = tokio::fs::read_to_string(file_path).await.map_err(|e| {
		AirError::FileSystem(format!("Failed to read file: {}", e))
	})?;

	let metadata = index.files.get(file_path).ok_or_else(|| {
		AirError::Internal("File metadata not found in index".to_string())
	})?;

	let matches =
		FindMatchesWithContext(&content, query, case_sensitive, whole_word);

	let relevance = CalculateRelevance(&matches, metadata);

	Ok(SearchResult {
		file_name:A!(file_path.file_name() |> Default |> Lossy),
		language:metadata.language.clone(),
		matches,
		path:A!(file_path |> Lossy),
		relevance,
	})
}
