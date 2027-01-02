//! # LibraryAir::Indexing::Background::ReactorIndexer::Entry::Start: spawn one background indexing owner on the current Tokio runtime

/// Spawn one background indexing owner on the current Tokio runtime.
///
/// `Sink` receives typed transition events in outbox order.
pub fn Fn(
	Options: Options,

	Context: Arc<BackgroundIndexerContext>,

	Sink: impl FnMut(Event) + Send + 'static,
) -> Handle {
	let Options = Options.Normalized();

	let View: Latest<Arc<Snapshot>> = Latest::new(Arc::new(Snapshot {
		Generation: 0,

		Running: false,

		Closed: false,

		Enabled: false,

		Watcher_Running: false,

		Periodic_Active: false,

		In_Flight: 0,

		Max_In_Flight: Options.Max_In_Flight,

		Pending_Changes: 0,

		Is_Corrupted: false,

		Settings: Index_Settings::default(),

		Counters: Counters::default(),

		Ledger: Vec::new(),

		Ledger_Dropped: 0,

		Runtime: None,
	}));

	let Slot: Actor_Slot = Arc::new(Mutex::new(None));

	let Slot_For_Sink = Arc::clone(&Slot);

	let (Operations, Forward_Task) =
		spawn_operations::<Report, String, Forward, _>(
			Forward,
			Options.Completion_Capacity,
			Options.Max_In_Flight,
			move |Item| {
				let Some(Actor) = Slot_Lock(&Slot_For_Sink).clone() else {
					return;
				};

				let Retry = Actor.clone();

				match Actor.try_send(Command::Completed(Item)) {
					Ok(()) => {},

					Err(tokio::sync::mpsc::error::TrySendError::Full(
						Pending,
					)) => {
						// At most `Max_In_Flight` completions can need this
						// bounded fallback: each admitted operation settles
						// exactly once.
						let _ = Hosted::Execution::Spawn::Owned(
							Hosted::Execution::Lane::ExecutionLane::Background,
							async move {
								let _ = Retry.send(Pending).await;
							},
						);
					},

					Err(tokio::sync::mpsc::error::TrySendError::Closed(_)) => {
					},
				}
			},
		);

	let (Actor, _Runner) = spawn(
		Owner {
			Options: Options.clone(),

			Context,

			Operations: Some(Operations),

			Forward_Task: Some(Forward_Task),

			Actor_Slot: Arc::clone(&Slot),

			Observation_Overflow: Arc::new(AtomicU64::new(0)),

			View: View.clone(),

			In_Flight: BBTreeMap::new(),

			Pending: Hosted::Debounce::Coalescer::New(
				Hosted::Debounce::Options::New(
					Options.Debounce,
					Options.Max_Pending,
				),
			),

			Settings: Index_Settings::default(),

			Generation: 0,

			Starts: 0,

			Running: false,

			Closed: false,

			Watcher: None,

			Watcher_Running: false,

			Timers: Timers::default(),

			Ledger: Ring::new(Options.Ledger),

			Counters: Counters::default(),
		},
		Options.Capacity,
		Sink,
	);

	*Slot_Lock(&Slot) = Some(Actor.clone());

	Handle { Inner: Arc::new(Handle_Inner { Actor, View }) }
}

use std::{
	sync::{
		Arc,
		Mutex,
		atomic::AtomicU64,
	},
};

use bbtree::unsync::BBTreeMap;

use ::Reactor::{
	Actor::spawn,
	Latest,
	Ring,
	spawn_operations,
};

use crate::Indexing::Background::Max::BackgroundIndexerContext::MaxBackgroundIndexerContext as BackgroundIndexerContext;
use crate::Indexing::Background::ReactorIndexer::{
	Handle::{
		Inner::Struct as Handle_Inner,
		Struct as Handle,
	},
	Outcome::Report::Struct as Report,
	Protocol::{
		Command::Enum as Command,
		Event::Enum as Event,
	},
	Session::{
		Actor_Slot::Type as Actor_Slot,
		Forward::Struct as Forward,
		Owner::Struct as Owner,
		Slot_Lock::Fn as Slot_Lock,
		Timers::Struct as Timers,
	},
	View::{
		Counters::Struct as Counters,
		Index_Settings::Struct as Index_Settings,
		Options::Struct as Options,
		Snapshot::Struct as Snapshot,
	},
};
