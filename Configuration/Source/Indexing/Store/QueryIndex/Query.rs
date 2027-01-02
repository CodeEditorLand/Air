//! # LibraryAir::Indexing::Store::QueryIndex::Query: literal, regex, fuzzy and exact index queries and match helpers

#[path = "Query/QueryIndexLiteral.rs"]
pub mod QueryIndexLiteral;

#[path = "Query/QueryIndexRegex.rs"]
pub mod QueryIndexRegex;

#[path = "Query/QueryIndexFuzzy.rs"]
pub mod QueryIndexFuzzy;

#[path = "Query/QueryIndexExact.rs"]
pub mod QueryIndexExact;

#[path = "Query/FindMatchesInFile.rs"]
pub mod FindMatchesInFile;

#[path = "Query/FindMatchesWithContext.rs"]
pub mod FindMatchesWithContext;

#[path = "Query/FindWholeWordMatch.rs"]
pub mod FindWholeWordMatch;
