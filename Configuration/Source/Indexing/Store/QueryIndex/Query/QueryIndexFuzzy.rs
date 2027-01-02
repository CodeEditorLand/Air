//! # LibraryAir::Indexing::Store::QueryIndex::Query::QueryIndexFuzzy: fuzzy search: find the query substring per line, measure its Levenshtein distance (always 0 for the found substring) and scale relevance by 0.8

/// Fuzzy search: find the query substring per line, measure its Levenshtein
/// distance (always 0 for the found substring) and scale relevance by 0.8.
pub async fn Fn(
	query: &str,

	case_sensitive: bool,

	path_filter: Option<&str>,

	language_filter: Option<&str>,

	index: &FileIndex,

	results: &mut Vec<SearchResult>,
) {
	let query_lower = query.to_lowercase();

	for (file_path, metadata) in &index.Body.files {
		if results.len() >= 1000 {
			break;
		}

		if !MatchesFilters(file_path, metadata, path_filter, language_filter) {
			continue;
		}

		match tokio::fs::read_to_string(file_path).await {
			Ok(content) => {
				let matches =
					FindFuzzyMatches(&content, &query_lower, case_sensitive, {
						let Eliminated: usize = 2;

						Eliminated
					});

				if !matches.is_empty() {
					let relevance =
						CalculateRelevance(&matches, metadata) * 0.8; // Fuzzy matches have lower relevance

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
				FindFuzzyMatches::Fn as FindFuzzyMatches,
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
