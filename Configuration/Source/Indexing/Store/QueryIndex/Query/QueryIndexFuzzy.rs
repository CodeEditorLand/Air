use std::path::PathBuf;
use regex::Regex;
use crate::AirError;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Indexing::State::CreateState::Contract::FileMetadata::Struct as FileMetadata;
use crate::Result;
use crate::dev_log;
use crate::Indexing::Store::QueryIndex::Find::CalculateRelevance::Fn as CalculateRelevance;
use crate::Indexing::Store::QueryIndex::Find::FindFuzzyMatches::Fn as FindFuzzyMatches;
use crate::Indexing::Store::QueryIndex::Find::MatchesFilters::Fn as MatchesFilters;
use crate::Indexing::Store::QueryIndex::Max::SearchResult::Struct as SearchResult;

/// Fuzzy search: find the query substring per line, measure its Levenshtein
/// distance (always 0 for the found substring) and scale relevance by 0.8.
pub async fn Fn(
	query:&str,

	case_sensitive:bool,

	path_filter:Option<&str>,

	language_filter:Option<&str>,

	index:&FileIndex,

	results:&mut Vec<SearchResult>,
) {
	let query_lower = query.to_lowercase();

	for (file_path, metadata) in &index.files {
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
						let Eliminated:usize = 2;

						Eliminated
					});

				if !matches.is_empty() {
					let relevance =
						CalculateRelevance(&matches, metadata) * 0.8; // Fuzzy matches have lower relevance

					results.push(SearchResult {
						file_name:A!(file_path.file_name() |> Default |> Lossy),
						language:metadata.language.clone(),
						matches,
						path:A!(file_path |> Lossy),
						relevance,
					});
				}
			},

			Err(_) => {},
		}
	}
}
