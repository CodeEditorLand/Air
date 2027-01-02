//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::Admission::Admit: admit one job without waiting for a permit, or refuse it

impl super::super::Struct {
	/// Admit one job without waiting for a permit, or refuse it.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer::Session::Owner) fn Admit(
		&mut self,

		Job: Job,

		Waiters: Vec<oneshot::Sender<Result<Report, String>>>,

		out: &mut Outbox<Event>,
	) -> Result<RequestKey, String> {
		let Kind = Job.Kind();

		if self.Closed {
			return Err(self.Refuse(
				Kind,
				String::from("background indexer is shut down"),
				Waiters,
				out,
			));
		}

		let Some(Operations) = self.Operations.clone() else {
			return Err(self.Refuse(
				Kind,
				String::from("background indexer is shut down"),
				Waiters,
				out,
			));
		};

		let Context = self.Context.clone();

		let Slot = self.Actor_Slot.clone();

		let Overflow = self.Observation_Overflow.clone();

		let Generation = self.Generation;

		let Task_Job = Job.clone();

		let Handle = match Operations.try_submit_timeout(
			async move {
				Run_Job(Context, Task_Job, Slot, Overflow, Generation).await
			},
			self.Options.Timeout,
		) {
			Ok(Handle) => Handle,

			Err(SubmitError::Overloaded(_)) => {
				let Message = format!(
					"background indexer is at capacity ({} in flight); retry \
					 later",
					self.Options.Max_In_Flight
				);

				return Err(self.Refuse(Kind, Message, Waiters, out));
			},

			Err(SubmitError::Closed(_)) => {
				return Err(self.Refuse(
					Kind,
					String::from("background indexer is shut down"),
					Waiters,
					out,
				));
			},
		};

		let Op = Handle.key();

		// The owner tracks settlement by RequestKey; detaching keeps the
		// operation running for the proactor without an armed caller handle.
		Handle.detach();

		self.In_Flight
			.insert(Op, Flight { Generation: self.Generation, Job, Waiters });

		self.Counters.Submitted += 1;

		out.push(Event::Started_Job {
			Op,
			Job: Kind,
			Generation: self.Generation,
		});

		self.Publish();

		Ok(Op)
	}
}

use ::Reactor::{
	Actor::Outbox,
	RequestKey,
	SubmitError,
};
use tokio::sync::oneshot;

use crate::Indexing::Background::ReactorIndexer::{
	Outcome::Report::Struct as Report,
	Protocol::Event::Enum as Event,
	Session::{
		Flight::Struct as Flight,
		Job::Enum as Job,
	},
	Worker::Run_Job::Fn as Run_Job,
};
