//! # LibraryAir::Indexing::Background::ReactorIndexer::Outcome: typed job results and bounded ledger rows
//!
//! ## Contract
//!
//! - `Report::Struct`: typed result of one admitted job (`T` of
//!   `Operations<Report, String>`); `Report::Empty::Fn` builds the empty report
//!   of a kind under a generation.
//! - `Record::Struct`: bounded outcome-ledger row of one settled operation.
//!
//! ## Limits
//!
//! - Rows hold only the job kind, outcome kind, counters and message, never the
//!   path list of a batch; full reports go to the awaiting caller.

#[path = "Outcome/Report.rs"]
pub mod Report;

#[path = "Outcome/Record.rs"]
pub mod Record;
