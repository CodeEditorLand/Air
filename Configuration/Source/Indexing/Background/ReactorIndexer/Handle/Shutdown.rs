//! # LibraryAir::Indexing::Background::ReactorIndexer::Handle::Shutdown: gracefully shut the owner down and await its reply

impl super::Struct {
	/// Gracefully shut the owner down and await its reply.
	///
	/// # Errors
	///
	/// Returns a closed-owner or dropped-reply message.
	pub async fn Shutdown(&self) -> Result<Stop_Reply, String> {
		let (Reply, Response) = oneshot::channel();

		self.Inner
			.Actor
			.send(Command::Shutdown { Reply: Some(Reply) })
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
