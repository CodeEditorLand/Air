//! # LibraryAir::Indexing::State::UpdateState::Add: index entry additions, removals and metadata/symbol updates

#[path = "Add/AddFileToIndex.rs"]
pub mod AddFileToIndex;

#[path = "Add/RemoveFileFromIndex.rs"]
pub mod RemoveFileFromIndex;

#[path = "Add/RemoveFilesFromIndex.rs"]
pub mod RemoveFilesFromIndex;

#[path = "Add/UpdateIndexMetadata.rs"]
pub mod UpdateIndexMetadata;

#[path = "Add/UpdateFileMetadata.rs"]
pub mod UpdateFileMetadata;

#[path = "Add/UpdateFileSymbols.rs"]
pub mod UpdateFileSymbols;
