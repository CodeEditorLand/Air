//! # LibraryAir::Indexing::Background::ReactorIndexer::Vocabulary: closed job and outcome vocabularies
//!
//! ## Contract
//!
//! - `Record_Kind::Enum`: closed outcome vocabulary of one ledger record.
//! - `Job_Kind::Enum`: closed job-kind vocabulary of admitted background
//!   indexing jobs.
//!
//! ## Limits
//!
//! - Pure vocabulary; no behavior.

#[path = "Vocabulary/Record_Kind.rs"]
pub mod Record_Kind;

#[path = "Vocabulary/Job_Kind.rs"]
pub mod Job_Kind;
