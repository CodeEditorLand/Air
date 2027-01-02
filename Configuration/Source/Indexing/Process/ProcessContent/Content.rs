//! # LibraryAir::Indexing::Process::ProcessContent::Content: content conversion, counts, binary detection and truncation

#[path = "Content/ContentToString.rs"]
pub mod ContentToString;

#[path = "Content/IsBinaryContent.rs"]
pub mod IsBinaryContent;

#[path = "Content/GetLineCount.rs"]
pub mod GetLineCount;

#[path = "Content/GetCharCount.rs"]
pub mod GetCharCount;

#[path = "Content/TruncateContent.rs"]
pub mod TruncateContent;
