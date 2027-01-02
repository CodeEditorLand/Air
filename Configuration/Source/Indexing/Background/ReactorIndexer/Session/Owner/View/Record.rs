//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::View::Record: append one row to the bounded outcome ledger

impl super::super::Struct {
	/// Append one row to the bounded outcome ledger.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer::Session::Owner) fn Record(
		&mut self,
		Row: Record,
	) {
		let _ = self.Ledger.push(Row);
	}
}

use crate::Indexing::Background::ReactorIndexer::Outcome::Record::Struct as Record;
