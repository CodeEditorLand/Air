//! # LibraryAir::Indexing::Store::QueryIndex: query the file index
//!
//! ## Contract
//!
//! - `QueryIndexSearch(&FileIndex, <Query>, <PathFilter>, <LanguageFilter>) ->
//!   Result<PaginatedSearchResults>`: sanitizes the query, runs literal, regex,
//!   fuzzy or exact matching, sorts by relevance descending and returns the
//!   requested 0-indexed page (clamped) with `max_results` defaulting to 100
//!   and capped at 1000.
//! - `SanitizeSearchQuery(<Query>) -> Result<String>`: strips NUL and control
//!   characters and refuses a result longer than 1000 bytes.
//! - `MatchesFilters(<Path>, <Metadata>, <PathFilter>, <LanguageFilter>) ->
//!   bool`: path substring and exact language filters.
//! - `SearchQuery`, `SearchMode`, `SearchResult`, `SearchMatch` and
//!   `PaginatedSearchResults`: query, result and pagination records;
//!   `PaginatedSearchResults` iterates over its `results`.
//! - Refuses a sanitized query longer than 1000 bytes: `SanitizeSearchQuery`
//!   returns `AirError::Validation` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - It searches file names and file contents, not `symbol_index`.
//! - Per-file read errors are silently skipped, not logged.
//! - Literal mode looks up the whole query as one token in `content_index` and
//!   matches substrings only in file names; its content pass is not capped at
//!   1000 results, while the filename pass and the regex, fuzzy and exact modes
//!   are.
//! - Only literal content matches fill `context_before` and `context_after`;
//!   regex, fuzzy and exact matches leave both empty.
//! - `SearchMode::Regex` with no precompiled `Regex` silently yields no results
//!   when the query does not compile.
//! - `FindFuzzyMatches` finds the exact query substring before computing the
//!   Levenshtein distance, so the distance is always 0 and no typo tolerance
//!   occurs.
//! - `QueryIndexExact` ignores its `case_sensitive` argument and always
//!   searches case-sensitively as whole words.
//! - `FindWholeWordMatch` uses byte offsets as character indices, so non-ASCII
//!   lines can misplace boundaries or panic on a non-char-boundary slice.

use std::path::PathBuf;

use regex::Regex;

use crate::{
	AirError,
	Indexing::State::CreateState::{FileIndex, FileMetadata},
	Result,
	dev_log,
};

/// Default number of search results per page when `max_results` is 0.
pub const MaxSearchResultsDefault:u32 = 100;

/// One search request: text, mode, matching options and pagination.
#[derive(Debug, Clone)]
pub struct SearchQuery {

	/// Search text
	pub query:String,

	/// Query mode (regex, literal, fuzzy)
	pub mode:SearchMode,

	/// Case sensitive search
	pub case_sensitive:bool,

	/// Exact word match
	pub whole_word:bool,

	/// Regex pattern (only for regex mode)
	pub regex:Option<Regex>,

	/// Maximum results per page
	pub max_results:u32,

	/// Page number for pagination
	pub page:u32,
}

/// How the query text is matched against files.
#[derive(Debug, Clone, PartialEq)]
pub enum SearchMode {

	/// Literal text search
	Literal,

	/// Regular expression search
	Regex,

	/// Fuzzy search with typo tolerance
	Fuzzy,

	/// Exact match
	Exact,
}

/// One matching file with its matches and relevance score.
#[derive(Debug, Clone)]
pub struct SearchResult {

	/// File path
	pub path:String,

	/// File name
	pub file_name:String,

	/// Matched lines with context
	pub matches:Vec<SearchMatch>,

	/// Relevance score (higher = more relevant)
	pub relevance:f64,

	/// Matched language (if applicable)
	pub language:Option<String>,
}

/// One match inside a file line with surrounding context.
#[derive(Debug, Clone)]
pub struct SearchMatch {

	/// Line number (1-indexed)
	pub line_number:u32,

	/// Line content
	pub line_content:String,

	/// Match start position
	pub match_start:usize,

	/// Match end position
	pub match_end:usize,

	/// Lines before match for context
	pub context_before:Vec<String>,

	/// Lines after match for context
	pub context_after:Vec<String>,
}

/// One page of ranked search results and the total count.
#[derive(Debug, Clone)]
pub struct PaginatedSearchResults {

	/// Current page of results
	pub results:Vec<SearchResult>,

	/// Total number of results (across all pages)
	pub total_count:u32,

	/// Current page number (0-indexed)
	pub page:u32,

	/// Number of pages
	pub total_pages:u32,

	/// Results per page
	pub page_size:u32,
}

impl IntoIterator for PaginatedSearchResults {

	type Item = SearchResult;

	type IntoIter = std::vec::IntoIter<SearchResult>;

	fn into_iter(self) -> Self::IntoIter { self.results.into_iter() }
}

impl<'a> IntoIterator for &'a PaginatedSearchResults {

	type Item = &'a SearchResult;

	type IntoIter = std::slice::Iter<'a, SearchResult>;

	fn into_iter(self) -> Self::IntoIter { self.results.iter() }
}

/// Run a search in the selected mode, rank the results by relevance and
/// return the requested page.
///
/// # Errors
///
/// Returns `AirError::Validation` when `SanitizeSearchQuery` rejects the
/// query; per-file read and regex-compile failures are skipped.
pub async fn QueryIndexSearch(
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
		b.relevance
			.total_cmp(&a.relevance)
			.then_with(|| a.path.cmp(&b.path))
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

/// Remove NUL and control characters from `query`.
///
/// # Errors
///
/// Returns `AirError::Validation` when the sanitized query is longer than
/// 1000 bytes.
pub fn SanitizeSearchQuery(query:&str) -> Result<String> {

	// Remove null bytes and control characters
	let sanitized:String =
		query.chars().filter(|c| *c != '\0' && !c.is_control()).collect();

	// Limit query length
	if sanitized.len() > 1000 {
		return Err(AirError::Validation(
			"Search query exceeds maximum length of 1000 characters"
				.to_string(),
		));
	}

	Ok(sanitized)
}

/// Literal search: look up the whole query as a token in `content_index`
/// and match it as a filename substring.
async fn QueryIndexLiteral(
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

/// Regex search mode
async fn QueryIndexRegex(
	regex:&Regex,

	path_filter:Option<&str>,

	language_filter:Option<&str>,

	index:&FileIndex,

	results:&mut Vec<SearchResult>,
) {

	for (file_path, metadata) in &index.files {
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

/// Fuzzy search: find the query substring per line, measure its Levenshtein
/// distance (always 0 for the found substring) and scale relevance by 0.8.
async fn QueryIndexFuzzy(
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

/// Exact match search (whole word, case-sensitive)
async fn QueryIndexExact(
	query:&str,

	_case_sensitive:bool,

	path_filter:Option<&str>,

	language_filter:Option<&str>,

	index:&FileIndex,

	results:&mut Vec<SearchResult>,
) {

	for (file_path, metadata) in &index.files {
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

/// Find matches in a single file with context
async fn FindMatchesInFile(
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

/// Find matches in content with surrounding context
fn FindMatchesWithContext(
	content:&str,

	query:&str,

	case_sensitive:bool,

	whole_word:bool,
) -> Vec<SearchMatch> {

	let mut matches = Vec::new();

	let lines:Vec<&str> = content.lines().collect();

	let search_in = |line:&str| -> Option<(usize, usize)> {
		let line_to_search =
			if case_sensitive { line.to_string() } else { line.to_lowercase() };

		let query_to_find = if case_sensitive {
			query.to_string()
		} else {
			query.to_lowercase()
		};

		(if whole_word {
			FindWholeWordMatch(&line_to_search, &query_to_find)
		} else {
			line_to_search.find(&query_to_find)
		})
		.map(|s| (s, s + query.len()))
	};

	for (line_idx, line) in lines.iter().enumerate() {
		match search_in(line) {
			Some((match_start, match_end)) => {
				// Get context lines (2 before, 2 after)
				let context_start = line_idx.saturating_sub(2);

				let context_end = (line_idx + 3).min(lines.len());

				let context_before = lines[context_start..line_idx]
					.iter()
					.map(|s| s.to_string())
					.collect();

				matches.push(SearchMatch {
					context_after:lines[line_idx + 1..context_end]
						.iter()
						.map(|s| s.to_string())
						.collect(),
					context_before,
					line_content:line.to_string(),
					line_number:line_idx as u32 + 1,
					match_end,
					match_start,
				});
			},

			_ => {},
		}
	}

	matches
}

/// Find whole word match with word boundary detection
fn FindWholeWordMatch(line:&str, word:&str) -> Option<usize> {

	let mut start = 0;

	while let Some(pos) = line[start..].find(word) {
		let actual_pos = start + pos;

		// Check word boundary before
		let valid_before = actual_pos == 0
			|| line
				.chars()
				.nth(actual_pos - 1)
				.map_or(true, |c| !c.is_alphanumeric() && c != '_');

		// Check word boundary after
		let match_end = actual_pos + word.len();

		if valid_before
			&& (match_end == line.len()
				|| line
					.chars()
					.nth(match_end)
					.map_or(true, |c| !c.is_alphanumeric() && c != '_'))

		{
			return Some(actual_pos);
		}

		start = actual_pos + 1;
	}

	None
}

/// Find regex matches in content
fn FindRegexMatches(content:&str, regex:&Regex) -> Vec<SearchMatch> {

	let mut matches = Vec::new();

	let lines:Vec<&str> = content.lines().collect();

	for (line_idx, line) in lines.iter().enumerate() {
		let line_number = line_idx as u32 + 1;

		for mat in regex.find_iter(line) {
			matches.push(SearchMatch {
				context_after:Vec::new(),
				context_before:Vec::new(),
				line_content:line.to_string(),
				line_number,
				match_end:mat.end(),
				match_start:mat.start(),
			});
		}
	}

	matches
}

/// Find the query substring on each line and keep it when its Levenshtein
/// distance to the query is within `max_distance`.
fn FindFuzzyMatches(
	content:&str,

	query:&str,

	case_sensitive:bool,

	max_distance:usize,
) -> Vec<SearchMatch> {

	let mut matches = Vec::new();

	let lines:Vec<&str> = content.lines().collect();

	for (line_idx, line) in lines.iter().enumerate() {
		let line_to_search =
			if case_sensitive { line.to_string() } else { line.to_lowercase() };

		// Calculate Levenshtein distance for fuzzy matching
		match line_to_search.find(query) {
			Some(pos) => {
				// Check if the match is within the MaxDistance threshold
				let distance = CalculateLevenshteinDistance(
					&line_to_search[pos..pos.saturating_add(query.len())],

					query,
				);

				if distance <= max_distance {
					matches.push(SearchMatch {
						context_after:Vec::new(),
						context_before:Vec::new(),
						line_content:line.to_string(),
						line_number:line_idx as u32 + 1,
						match_end:pos + query.len(),
						match_start:pos,
					});
				}
			},

			None => {},
		}
	}

	matches
}

/// Find exact matches (word boundary and case-sensitive)
fn FindExactMatches(content:&str, query:&str) -> Vec<SearchMatch> {

	FindMatchesWithContext(content, query, true, true)
}

/// Calculate Levenshtein distance between two strings
fn CalculateLevenshteinDistance(s1:&str, s2:&str) -> usize {

	let s1_chars:Vec<char> = s1.chars().collect();

	let s2_chars:Vec<char> = s2.chars().collect();

	let len1 = s1_chars.len();

	let len2 = s2_chars.len();

	// Create a 2D matrix to store distances
	let mut dp = vec![vec![0usize; len2 + 1]; len1 + 1];

	// Initialize the matrix
	for i in 0..=len1 {
		dp[i][0] = i;
	}

	for j in 0..=len2 {
		dp[0][j] = j;
	}

	// Calculate distances
	for i in 1..=len1 {
		for j in 1..=len2 {
			if s1_chars[i - 1] == s2_chars[j - 1] {
				dp[i][j] = dp[i - 1][j - 1];
			} else {
				dp[i][j] =
					1 + dp[i - 1][j].min(dp[i][j - 1]).min(dp[i - 1][j - 1]);
			}
		}
	}

	dp[len1][len2]
}

/// Calculate relevance score for search results
fn CalculateRelevance(matches:&[SearchMatch], metadata:&FileMetadata) -> f64 {

	let match_count = matches.len();

	// Base relevance: ratio of matching lines to total lines
	let mut relevance =
		(match_count as f64 / (metadata.line_count.unwrap_or(1) as f64)) * 10.0;

	// Bonus for more matches
	if match_count > 0 {
		relevance += (match_count as f64).log10() * 0.5;
	}

	// Bonus for recently modified files
	let days_old = (chrono::Utc::now() - metadata.modified).num_days() as f64;

	relevance += 1.0 / (days_old + 1.0).max(1.0);

	relevance.min(10.0).max(0.0)
}

/// Return whether the file path contains `path_filter` and the metadata's
/// language equals `language_filter` (exact, case-sensitive) when either is
/// given.
///
/// On Windows both sides are matched with `/` separators, so a filter written
/// as `src/test` matches the native `src\test` path. Unix matching is
/// unchanged (a backslash there is an ordinary filename character).
pub fn MatchesFilters(
	file_path:&PathBuf,

	metadata:&FileMetadata,

	path_filter:Option<&str>,

	language_filter:Option<&str>,
) -> bool {

	// Check path filter
	match path_filter {
		Some(search_path) => {
			let path_text = file_path.to_string_lossy();

			let matched = if cfg!(windows) {
				let filter_text = search_path.replace('\\', "/");

				path_text.replace('\\', "/").contains(filter_text.as_str())
			} else {
				path_text.contains(search_path)
			};

			if !matched {
				return false;
			}
		},

		None => {},
	}

	// Check language filter
	match language_filter {
		Some(lang) => {
			if metadata.language.as_deref() != Some(lang) {
				return false;
			}
		},

		None => {},
	}

	true
}
