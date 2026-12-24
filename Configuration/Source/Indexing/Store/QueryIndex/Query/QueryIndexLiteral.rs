use std::path::PathBuf;
use regex::Regex;
use crate::AirError;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Indexing::State::CreateState::Contract::FileMetadata::Struct as FileMetadata;
use crate::Result;
use crate::dev_log;
use crate::Indexing::Store::QueryIndex::Query::FindMatchesInFile::Fn as FindMatchesInFile;
use crate::Indexing::Store::QueryIndex::Find::MatchesFilters::Fn as MatchesFilters;
use crate::Indexing::Store::QueryIndex::Max::SearchResult::Struct as SearchResult;

/// Literal search: look up the whole query as a token in `content_index`
/// and match it as a filename substring.
pub async fn Fn(
	query:&str,

	case_sensitive:bool,

	whole_word:bool,

	path_filter:Option<&str>,

	language_filter:Option<&str>,

	index:&FileIndex,

	results:&mut Vec<SearchResult>,
) {
	let search_query =
		if case_sensitive { query.to_string() } else { query.to_lowercase() };

	// Search in content index first (faster)
	match index.content_index.get(&search_query.to_lowercase()) {
		Some(file_paths) => {
			for file_path in file_paths {
				match index.files.get(file_path) {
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
									if !search_result.matches.is_empty() {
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

	// Also search in file names. The index map is unordered, so iterate a
	// sorted view: the 1000-result cap and the emitted order must not depend
	// on hash iteration order.
	let mut IndexedPaths:Vec<(&PathBuf, &FileMetadata)> =
		index.files.iter().collect();

	IndexedPaths.sort_by(|A, B| A.0.cmp(B.0));

	for (file_path, metadata) in IndexedPaths {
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
				results.push(SearchResult {
					file_name,
					language:metadata.language.clone(),
					matches:Vec::new(),
					path:A!(file_path |> Lossy),
					relevance:0.3,
				});
			}
		}
	}
}
