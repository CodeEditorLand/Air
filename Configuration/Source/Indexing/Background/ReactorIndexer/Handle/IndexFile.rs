//! # LibraryAir::Indexing::Background::ReactorIndexer::Handle::IndexFile: index one file and await its report

impl super::Struct {
	/// Index one file and await its report.
	///
	/// # Errors
	///
	/// Returns a capacity, corruption, shutdown, cancellation, timeout or
	/// worker message.
	pub async fn IndexFile(
		&self,

		Path: impl Into<PathBuf>,
	) -> Result<Report, String> {
		let (Reply, Response) = oneshot::channel();

		self.Inner
			.Actor
			.send(Command::IndexFile { Path: Path.into(), Reply })
			.await
			.map_err(|_| String::from("background indexer is closed"))?;

		Response.await.map_err(|_| {
			String::from("background indexer dropped the request")
		})?
	}
}

use std::path::PathBuf;

use tokio::sync::oneshot;

use crate::Indexing::Background::ReactorIndexer::{
	Outcome::Report::Struct as Report,
	Protocol::Command::Enum as Command,
};
