//! # LibraryAir::Indexing::Store::QueryIndex::Query::QueryIndexRegex: regex search mode

/// Regex search mode
pub async fn Fn(
	regex: &Regex,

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
				let matches = FindRegexMatches(&content, regex);

				if !matches.is_empty() {
					let relevance = CalculateRelevance(&matches, metadata);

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
				FindRegexMatches::Fn as FindRegexMatches,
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
