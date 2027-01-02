//! # LibraryAir::Indexing::Store::QueryIndex::Max: search query/result types and paginated search execution

#[path = "Max/MaxSearchResultsDefault.rs"]
pub mod MaxSearchResultsDefault;

#[path = "Max/SearchQuery.rs"]
pub mod SearchQuery;

#[path = "Max/SearchMode.rs"]
pub mod SearchMode;

#[path = "Max/SearchResult.rs"]
pub mod SearchResult;

#[path = "Max/SearchMatch.rs"]
pub mod SearchMatch;

#[path = "Max/PaginatedSearchResults.rs"]
pub mod PaginatedSearchResults;

#[path = "Max/QueryIndexSearch.rs"]
pub mod QueryIndexSearch;

#[path = "Max/SanitizeSearchQuery.rs"]
pub mod SanitizeSearchQuery;
