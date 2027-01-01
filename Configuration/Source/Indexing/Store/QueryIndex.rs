//! # LibraryAir::Indexing::Store::QueryIndex: query the file index
//!
//! ## Contract
//!
//! - `QueryIndexSearch(&FileIndexRow, <Query>, <PathFilter>, <LanguageFilter>)
//!   -> Result<PaginatedSearchResultsRow>`: sanitizes the query, runs literal,
//!   regex, fuzzy or exact matching, sorts by relevance descending and returns
//!   the requested 0-indexed page (clamped) with `max_results` defaulting to
//!   100 and capped at 1000.
//! - `SanitizeSearchQuery(<Query>) -> Result<String>`: strips NUL and control
//!   characters and refuses a result longer than 1000 bytes.
//! - `MatchesFilters(<Path>, <Metadata>, <PathFilter>, <LanguageFilter>) ->
//!   bool`: path substring and exact language filters.
//! - `SearchQueryRow`, `SearchMode`, `SearchResultRow`, `SearchMatchRow` and
//!   `PaginatedSearchResultsRow`: query, result and pagination rows whose
//!   bodies carry the fields; a paginated result's body iterates over its
//!   `results`.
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

#[path = "QueryIndex/Max.rs"]
pub mod Max;

#[path = "QueryIndex/Query.rs"]
pub mod Query;

#[path = "QueryIndex/Find.rs"]
pub mod Find;

use std::path::PathBuf;

use regex::Regex;

use crate::{
	AirError,
	Indexing::State::CreateState::Contract::{
		FileIndex::{
			ContractFileIndex as FileIndexBody,
			FileIndexRow as FileIndex,
		},
		FileMetadata::{
			ContractFileMetadata as FileMetadataBody,
			FileMetadataRow as FileMetadata,
		},
	},
	Result,
	dev_log,
};
