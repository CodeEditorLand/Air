//! # LibraryAir::Indexing::Store::QueryIndex::Query::QueryIndexExact: exact match search (whole word, case-sensitive)

/// Exact match search (whole word, case-sensitive)
pub async fn Fn(
	query: &str,

	_case_sensitive: bool,

	path_filter: Option<&str>,

	language_filter: Option<&str>,

	index: &FileIndex,

	results: &mut Vec<SearchResult>,
) {
	for (file_path, metadata) in &index.Body.files {
		if results.len() >= 1000 {
			break;
		}

		if !MatchesFilters(file_path, metadata, path_filter, language_filter) {
			continue;
		}

		match tokio::fs::read_to_string(file_path).await {
			Ok(content) => {
				let matches = FindExactMatches(&content, query);

				if !matches.is_empty() {
					let relevance =
						CalculateRelevance(&matches, metadata) * 1.1; // Exact matches have higher relevance

					results.push(
						SearchResultBody {
							file_name: A!(file_path.file_name() |> Default |> Lossy),
							language: metadata.Body.language.clone(),
							matches,
							path: A!(file_path |> Lossy),
							relevance,
						}
						.Into_Row(),
					);
				}
			},

			Err(_) => {},
		}
	}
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
			Find::{
				CalculateRelevance::Fn as CalculateRelevance,
				FindExactMatches::Fn as FindExactMatches,
				MatchesFilters::Fn as MatchesFilters,
			},
			Max::SearchResult::{
				MaxSearchResult as SearchResultBody,
				SearchResultRow as SearchResult,
			},
		},
	},
	Result,
	dev_log,
};
