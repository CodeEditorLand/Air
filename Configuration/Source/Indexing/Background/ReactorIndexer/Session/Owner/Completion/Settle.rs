//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::Completion::Settle: settle one admitted job into counters, watcher, ledger, event, waiters and the published snapshot

impl super::super::Struct {
	/// Settle one admitted job: counters, watcher installation, ledger, event,
	/// waiters, published snapshot, then retry pending debounced work.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer::Session::Owner) fn Settle(
		&mut self,

		Op: RequestKey,

		Flight: Flight,

		Outcome: Operation_Outcome<Report, String>,

		out: &mut Outbox<Event>,
	) {
		let Generation = Flight.Generation;

		let Job_Kind = Flight.Job.Kind();

		let (Kind, Reply) = match Outcome {
			Operation_Outcome::Completed(Value) => {
				(Record_Kind::Completed, Ok(Value))
			},

			Operation_Outcome::Failed(Message)
			| Operation_Outcome::Degraded(Message) => {
				(Record_Kind::Failed, Err(Message))
			},

			Operation_Outcome::Cancelled => {
				(
					Record_Kind::Cancelled,
					Err(String::from("background indexing job was cancelled")),
				)
			},

			Operation_Outcome::TimedOut => {
				(
					Record_Kind::Timed_Out,
					Err(format!(
						"background indexing job exceeded the {:?} deadline",
						self.Options.Timeout
					)),
				)
			},
		};

		match Kind {
			Record_Kind::Completed => self.Counters.Completed += 1,

			Record_Kind::Failed => self.Counters.Failed += 1,

			Record_Kind::Cancelled => self.Counters.Cancelled += 1,

			Record_Kind::Timed_Out => self.Counters.Timed_Out += 1,

			_ => {},
		}

		let (Files_Indexed, Failures) = match &Reply {
			Ok(Value) => (Value.Files_Indexed, Value.Failures),

			Err(_) => (0, 0),
		};

		if Kind == Record_Kind::Completed {
			self.Counters.Files_Indexed += Files_Indexed as u64;

			self.Counters.Files_Failed += Failures as u64;
		}

		if let Ok(Value) = &Reply {
			if Value.Kind == Job_Kind::Watch {
				let Current = Generation == self.Generation
					&& self.Running
					&& self.Settings.Enabled
					&& matches!(
						&Flight.Job,

						Job::Watch { Paths }
							if Paths == &self.Settings.Watch_Paths
					);

				if Current {
					self.Close_Watcher();

					if let Some(Watcher) = &Value.Watcher {
						self.Watcher = Some(Watcher.clone());

						self.Watcher_Running = true;
					}
				}

				// A watcher from a superseded generation or stale paths is
				// never installed and closes when `Reply` drops below.
			}
		}

		let Message = Reply.as_ref().err().cloned();

		self.Record(Record {
			Op,
			Kind,
			Job: Some(Job_Kind),
			Generation,
			Files_Indexed,
			Failures,
			Message: Message.clone(),
		});

		out.push(Event::Settled {
			Op,
			Kind,
			Job: Job_Kind,
			Generation,
			Files_Indexed,
			Failures,
			Message,
		});

		for Waiter in Flight.Waiters {
			let _ = Waiter.send(Reply.clone());
		}

		self.Publish();

		// Completion-driven draining: a freed permit immediately retries aged
		// pending changes.
		let _ = self.Flush_Pending(false, out);

		self.Arm_Debounce_If_Needed();
	}
}

use ::Reactor::{
	Actor::Outbox,
	Outcome as Operation_Outcome,
	RequestKey,
};

use crate::Indexing::Background::ReactorIndexer::{
	Outcome::{
		Record::Struct as Record,
		Report::Struct as Report,
	},
	Protocol::Event::Enum as Event,
	Session::{
		Flight::Struct as Flight,
		Job::Enum as Job,
	},
	Vocabulary::{
		Job_Kind::Enum as Job_Kind,
		Record_Kind::Enum as Record_Kind,
	},
};
