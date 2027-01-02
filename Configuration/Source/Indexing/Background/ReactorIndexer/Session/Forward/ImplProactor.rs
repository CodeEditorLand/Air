//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Forward::ImplProactor: Reactor proactor trait implementation

impl ProactorTrait for super::Struct {
	type Completion = Completion<Report, String>;

	type Event = Completion<Report, String>;

	fn completed(
		&mut self,

		Item: Self::Completion,

		out: &mut Outbox<Self::Event>,
	) {
		out.push(Item);
	}
}

use ::Reactor::{
	Actor::{
		Outbox,
		Proactor as ProactorTrait,
	},
	Completion,
};

use crate::Indexing::Background::ReactorIndexer::Outcome::Report::Struct as Report;
