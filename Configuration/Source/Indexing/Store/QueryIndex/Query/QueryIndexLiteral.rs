//! # LibraryAir::Indexing::Store::QueryIndex::Query::QueryIndexLiteral: literal search: look up the whole query as a token in `content_index` and match it as a filename substring

/// Literal search: look up the whole query as a token in `content_index`
/// and match it as a filename substring.
pub async fn Fn(
	query: &str,

	case_sensitive: bool,

	whole_word: bool,

	path_filter: Option<&str>,

	language_filter: Option<&str>,

	index: &FileIndex,

	results: &mut Vec<SearchResult>,
) {
	let search_query =
		if case_sensitive { query.to_string() } else { query.to_lowercase() };

	// Search in content index first (faster)
	match index.Body.content_index.get(&search_query.to_lowercase()) {
		Some(file_paths) => {
			for file_path in file_paths {
				match index.Body.files.get(file_path) {
					Some(metadata) => {
						if MatchesFilters(
							file_path,
							metadata,
							path_filter,
							language_filter,
						) {
							match FindMatchesInFile(
								file_path,
								&search_query,
								case_sensitive,
								whole_word,
								index,
							)
							.await
							{
								Ok(search_result) => {
									if !search_result.Body.matches.is_empty() {
										results.push(search_result);
									}
								},

								Err(_) => {},
							}
						}
					},

					None => {},
				}
			}
		},

		None => {},
	}

	// Also search in file names. The ordered index map iterates in ascending
	// path order, so the 1000-result cap and the emitted order are
	// deterministic.
	for (file_path, metadata) in &index.Body.files {
		if results.len() >= 1000 {
			break;
		}

		let file_name = A!(file_path.file_name() |> Default |> Lossy);

		let name_to_search = if case_sensitive {
			file_name.clone()
		} else {
			file_name.to_lowercase()
		};

		if name_to_search.contains(&search_query) {
			if MatchesFilters(file_path, metadata, path_filter, language_filter)
			{
				// Filename match has lower relevance than content match
				results.push(
					SearchResultBody {
						file_name,
						language: metadata.Body.language.clone(),
						matches: Vec::new(),
						path: A!(file_path |> Lossy),
						relevance: 0.3,
					}
					.Into_Row(),
				);
			}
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
			Find::MatchesFilters::Fn as MatchesFilters,
			Max::SearchResult::{
				MaxSearchResult as SearchResultBody,
				SearchResultRow as SearchResult,
			},
			Query::FindMatchesInFile::Fn as FindMatchesInFile,
		},
	},
	Result,
	dev_log,
};
