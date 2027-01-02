//! # LibraryAir::Indexing::Background::ReactorIndexer::Handle::Stop: stop the active run generation

impl super::Struct {
	/// Stop the active run generation.
	///
	/// # Errors
	///
	/// Returns a closed-owner or dropped-reply message.
	pub async fn Stop(&self) -> Result<Stop_Reply, String> {
		let (Reply, Response) = oneshot::channel();

		self.Inner
			.Actor
			.send(Command::Stop { Reply })
			.await
			.map_err(|_| String::from("background indexer is closed"))?;

		Response
			.await
			.map_err(|_| String::from("background indexer dropped the request"))
	}
}

use tokio::sync::oneshot;

use crate::Indexing::Background::ReactorIndexer::{
	Protocol::Command::Enum as Command,
	Session::Stop_Reply::Struct as Stop_Reply,
};
