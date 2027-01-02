//! # LibraryAir::Indexing::Background::ReactorIndexer::Handle::Reconfigure: replace settings without advancing the generation

impl super::Struct {
	/// Replace settings without advancing the generation.
	///
	/// # Errors
	///
	/// Returns a closed-owner or dropped-reply message.
	pub async fn Reconfigure(
		&self,

		Settings: Index_Settings,
	) -> Result<Index_Settings, String> {
		let (Reply, Response) = oneshot::channel();

		self.Inner
			.Actor
			.send(Command::Reconfigure { Settings, Reply })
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
