//! # LibraryAir::Indexing::Background::ReactorIndexer::Handle::Drain: flush every pending debounced change as one batch and await its report

impl super::Struct {
	/// Flush every pending debounced change as one batch and await its report.
	///
	/// # Errors
	///
	/// Returns a capacity, corruption, shutdown, cancellation, timeout or
	/// worker message.
	pub async fn Drain(&self) -> Result<Report, String> {
		let (Reply, Response) = oneshot::channel();

		self.Inner
			.Actor
			.send(Command::Drain { Reply })
			.await
			.map_err(|_| String::from("background indexer is closed"))?;

		Response.await.map_err(|_| {
			String::from("background indexer dropped the request")
		})?
	}
}

use tokio::sync::oneshot;

use crate::Indexing::Background::ReactorIndexer::{
	Outcome::Report::Struct as Report,
	Protocol::Command::Enum as Command,
};
