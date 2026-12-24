use std::path::PathBuf;
use regex::Regex;
use crate::AirError;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Indexing::State::CreateState::Contract::FileMetadata::Struct as FileMetadata;
use crate::Result;
use crate::dev_log;
use crate::Indexing::Store::QueryIndex::Max::MaxSearchResultsDefault::Const as MaxSearchResultsDefault;
use crate::Indexing::Store::QueryIndex::Max::PaginatedSearchResults::Struct as PaginatedSearchResults;
use crate::Indexing::Store::QueryIndex::Query::QueryIndexExact::Fn as QueryIndexExact;
use crate::Indexing::Store::QueryIndex::Query::QueryIndexFuzzy::Fn as QueryIndexFuzzy;
use crate::Indexing::Store::QueryIndex::Query::QueryIndexLiteral::Fn as QueryIndexLiteral;
use crate::Indexing::Store::QueryIndex::Query::QueryIndexRegex::Fn as QueryIndexRegex;
use crate::Indexing::Store::QueryIndex::Max::SanitizeSearchQuery::Fn as SanitizeSearchQuery;
use crate::Indexing::Store::QueryIndex::Max::SearchMode::Enum as SearchMode;
use crate::Indexing::Store::QueryIndex::Max::SearchQuery::Struct as SearchQuery;

/// Run a search in the selected mode, rank the results by relevance and
/// return the requested page.
///
/// # Errors
///
/// Returns `AirError::Validation` when `SanitizeSearchQuery` rejects the
/// query; per-file read and regex-compile failures are skipped.
pub async fn Fn(
	index:&FileIndex,

	query:SearchQuery,

	path_filter:Option<String>,

	language_filter:Option<String>,
) -> Result<PaginatedSearchResults> {
	dev_log!(
		"indexing",
		"[QueryIndex] Searching for: '{}' (mode: {:?})",
		query.query,
		query.mode
	);

	// Sanitize search query
	let sanitized_query = SanitizeSearchQuery(&query.query)?;

	// Build search parameters
	let case_sensitive = query.case_sensitive;

	let whole_word = query.whole_word;

	let max_results = if query.max_results == 0 {
		MaxSearchResultsDefault
	} else {
		query.max_results.min(1000) // Cap at 1000 results
	};

	let mut all_results = Vec::new();

	// Search based on mode
	match query.mode {
		SearchMode::Literal => {
			QueryIndexLiteral(
				&sanitized_query,
				case_sensitive,
				whole_word,
				path_filter.as_deref(),
				language_filter.as_deref(),
				index,
				&mut all_results,
			)
			.await;
		},

		SearchMode::Regex => {
			match &query.regex {
				Some(regex) => {
					QueryIndexRegex(
						regex,
						path_filter.as_deref(),
						language_filter.as_deref(),
						index,
						&mut all_results,
					)
					.await;
				},

				None => {
					// Try to compile regex from query
					match Regex::new(&sanitized_query) {
						Ok(regex) => {
							QueryIndexRegex(
								&regex,
								path_filter.as_deref(),
								language_filter.as_deref(),
								index,
								&mut all_results,
							)
							.await;
						},

						Err(_) => {},
					}
				},
			}
		},

		SearchMode::Fuzzy => {
			QueryIndexFuzzy(
				&sanitized_query,
				case_sensitive,
				path_filter.as_deref(),
				language_filter.as_deref(),
				index,
				&mut all_results,
			)
			.await;
		},

		SearchMode::Exact => {
			QueryIndexExact(
				&sanitized_query,
				case_sensitive,
				path_filter.as_deref(),
				language_filter.as_deref(),
				index,
				&mut all_results,
			)
			.await;
		},
	}

	// Rank results by relevance, breaking ties by path so equal-scoring
	// matches from the unordered index maps always come out in the same
	// order.
	all_results.sort_by(|a, b| {
		b.relevance.total_cmp(&a.relevance).then_with(|| a.path.cmp(&b.path))
	});

	// Calculate pagination
	let total_count = all_results.len() as u32;

	let total_pages =
		if max_results == 0 { 0 } else { total_count.div_ceil(max_results) };

	let page = query.page.min(total_pages.saturating_sub(1));

	// Extract current page

	let end = ((page + 1) * max_results).min(total_count) as usize;

	let page_results = all_results[(page * max_results) as usize..end].to_vec();

	dev_log!(
		"indexing",
		"[QueryIndex] Search completed: {} total results, page {} of {}",
		total_count,
		page + 1,
		total_pages
	);

	Ok(PaginatedSearchResults {
		page,
		page_size:max_results,
		results:page_results,
		total_count,
		total_pages,
	})
}
