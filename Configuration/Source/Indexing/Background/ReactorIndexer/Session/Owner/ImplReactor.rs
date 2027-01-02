//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::ImplReactor: Reactor trait implementation

impl ReactorTrait for super::Struct {
	type Command = Command;

	type Event = Event;

	fn handle(&mut self, Message: Command, out: &mut Outbox<Event>) {
		match Message {
			Command::Start { Settings, Reply } => {
				self.Start(Settings, Reply, out);
			},

			Command::Stop { Reply } => {
				self.Stop(Reply, out);
			},

			Command::Reconfigure { Settings, Reply } => {
				self.Reconfigure(Settings, Reply, out);
			},

			Command::IndexFile { Path, Reply } => {
				self.Index_File(Path, Reply, out);
			},

			Command::IndexBatch { Paths, Reply } => {
				self.Index_Batch(Paths, Reply, out);
			},

			Command::Drain { Reply } => {
				self.Drain(Reply, out);
			},

			Command::Shutdown { Reply } => {
				self.Shutdown(Reply, out);
			},

			Command::Completed(Completion { key: Op, outcome: Outcome }) => {
				self.Completed(Op, Outcome, out);
			},

			Command::Observe { Changes } => {
				self.Observe(Changes);
			},

			Command::Debounce_Tick { Generation } => {
				self.Debounce_Tick(Generation, out);
			},

			Command::Periodic_Tick { Generation } => {
				self.Periodic_Tick(Generation, out);
			},
		}
	}
}

use ::Reactor::{
	Actor::{
		Outbox,
		Reactor as ReactorTrait,
	},
	Completion,
};

use crate::Indexing::Background::ReactorIndexer::Protocol::{
	Command::Enum as Command,
	Event::Enum as Event,
};
