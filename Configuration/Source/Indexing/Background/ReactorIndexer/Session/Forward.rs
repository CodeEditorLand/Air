//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Forward: forwards Operations completions into the owner's bounded mailbox

/// Forwards `Operations` completions into the owner's bounded mailbox.
pub(in crate::Indexing::Runtime::Background::ReactorIndexer) struct Struct;

#[path = "Forward/ImplProactor.rs"]
pub mod ImplProactor;
