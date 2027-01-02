//! # LibraryAir::Indexing::Background::ReactorIndexer::Handle::Start: start a new run generation with the given settings

impl super::Struct {
	/// Start a new run generation with the given settings.
	///
	/// # Errors
	///
	/// Returns a closed-owner, duplicate-start or dropped-reply message.
	pub async fn Start(&self, Settings: Index_Settings) -> Result<u64, String> {
		let (Reply, Response) = oneshot::channel();

		self.Inner
			.Actor
			.send(Command::Start { Settings, Reply })
			.await
			.map_err(|_| String::from("background indexer is closed"))?;

		Response.await.map_err(|_| {
			String::from("background indexer dropped the request")
		})?
	}
}

use tokio::sync::oneshot;

use crate::Indexing::Background::ReactorIndexer::{
	Protocol::Command::Enum as Command,
	View::Index_Settings::Struct as Index_Settings,
};
