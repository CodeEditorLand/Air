//! # Indexing::FileIndexer::FileIndexer::New: index construction, validation, indexing and search

#[path = "New/New.rs"]
pub mod New;

#[path = "New/ValidateAndExpandPath.rs"]
pub mod ValidateAndExpandPath;

#[path = "New/VerifyIndexIntegrity.rs"]
pub mod VerifyIndexIntegrity;

#[path = "New/IndexDirectory.rs"]
pub mod IndexDirectory;

#[path = "New/SearchFiles.rs"]
pub mod SearchFiles;

#[path = "New/SearchSymbols.rs"]
pub mod SearchSymbols;

#[path = "New/CollectSymbols.rs"]
pub mod CollectSymbols;
