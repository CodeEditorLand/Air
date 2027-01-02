//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::Admission::Supersede: cancel every live flight in Operations, reply to its waiters and record it as invalidated

impl super::super::Struct {
	/// Cancel every live flight in `Operations`, reply to its waiters and
	/// record it as invalidated. Returns how many flights were superseded.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer::Session::Owner) fn Supersede(
		&mut self,
		Reason: &str,
	) -> usize {
		let Flights: Vec<(RequestKey, Flight)> =
			std::mem::take(&mut self.In_Flight).into_iter().collect();

		let Count = Flights.len();

		for (Op, Flight) in Flights {
			self.Counters.Invalidated += 1;

			self.Record(Record {
				Op,
				Kind: Record_Kind::Invalidated,
				Job: Some(Flight.Job.Kind()),
				Generation: Flight.Generation,
				Files_Indexed: 0,
				Failures: 0,
				Message: Some(Reason.to_string()),
			});

			for Waiter in Flight.Waiters {
				let _ = Waiter.send(Err(Reason.to_string()));
			}

			if let Some(Operations) = self.Operations.clone() {
				let _ = Hosted::Execution::Spawn::Owned(
					Hosted::Execution::Lane::ExecutionLane::Background,
					async move {
						let _ = Operations.cancel(Op).await;
					},
				);
			}
		}

		Count
	}
}

use ::Reactor::RequestKey;

use crate::Indexing::Background::ReactorIndexer::{
	Outcome::Record::Struct as Record,
	Session::Flight::Struct as Flight,
	Vocabulary::Record_Kind::Enum as Record_Kind,
};
