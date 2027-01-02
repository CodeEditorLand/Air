//! # Indexing::FileIndexer::FileIndexer::Get: file index queries, corruption recovery and `Clone`

#[path = "Get/GetFileSymbols.rs"]
pub mod GetFileSymbols;

#[path = "Get/GetFileInfo.rs"]
pub mod GetFileInfo;

#[path = "Get/GetIndexStatistics.rs"]
pub mod GetIndexStatistics;

#[path = "Get/RecoverFromCorruption.rs"]
pub mod RecoverFromCorruption;

#[path = "Get/ImplClone.rs"]
pub mod ImplClone;
