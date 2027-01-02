//! # LibraryAir::Indexing::Store::QueryIndex::Find: exact, fuzzy and regex matching, relevance and filters

#[path = "Find/FindRegexMatches.rs"]
pub mod FindRegexMatches;

#[path = "Find/FindFuzzyMatches.rs"]
pub mod FindFuzzyMatches;

#[path = "Find/FindExactMatches.rs"]
pub mod FindExactMatches;

#[path = "Find/CalculateLevenshteinDistance.rs"]
pub mod CalculateLevenshteinDistance;

#[path = "Find/CalculateRelevance.rs"]
pub mod CalculateRelevance;

#[path = "Find/MatchesFilters.rs"]
pub mod MatchesFilters;

#[path = "Find/ImplFor &.rs"]
pub mod ImplForRef;
