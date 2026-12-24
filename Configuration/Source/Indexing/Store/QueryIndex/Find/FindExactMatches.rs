use std::path::PathBuf;
use regex::Regex;
use crate::AirError;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Indexing::State::CreateState::Contract::FileMetadata::Struct as FileMetadata;
use crate::Result;
use crate::dev_log;
use crate::Indexing::Store::QueryIndex::Query::FindMatchesWithContext::Fn as FindMatchesWithContext;
use crate::Indexing::Store::QueryIndex::Max::SearchMatch::Struct as SearchMatch;

/// Find exact matches (word boundary and case-sensitive)
pub fn Fn(content:&str, query:&str) -> Vec<SearchMatch> {
	FindMatchesWithContext(content, query, true, true)
}
