//! # LibraryAir::Indexing::Background::ReactorIndexer::Entry::StartAll: start or restart background indexing through the owner stored on the context

/// Start (or restart) background indexing through the owner stored on the
/// context. Returns legacy-shaped handles: `Ok((None, None))` because the
/// stored `Handle` owns the task lifetimes.
pub async fn Fn(
	Context: Arc<BackgroundIndexerContext>,

	Watch_Paths: Vec<PathBuf>,
) -> crate::Result<(
	Option<tokio::task::JoinHandle<()>>,
	Option<tokio::task::JoinHandle<()>>,
)> {
	let Settings = Index_Settings::From_Context(&Context, Watch_Paths).await;

	let Handle = {
		let mut Slot = Context.reactor.lock().await;

		let Existing = match &*Slot {
			Some(Existing)
				if !Existing.is_closed() && !Existing.Snapshot().Closed =>
			{
				Some(Existing.clone())
			},

			_ => None,
		};

		match Existing {
			Some(Existing) => Existing,

			None => {
				let Started =
					Start(Options::default(), Context.clone(), |_| {});

				*Slot = Some(Started.clone());

				Started
			},
		}
	};

	match Handle.Start(Settings).await {
		Ok(Generation) => {
			dev_log!(
				"indexing",
				"[StartWatcher] Background indexing reactor started \
				 (generation {})",
				Generation
			);
		},

		Err(Error) => {
			dev_log!(
				"indexing",
				"warn: [StartWatcher] Background indexing reactor refused \
				 start: {}",
				Error
			);
		},
	}

	Ok((None, None))
}

use std::{
	path::PathBuf,
	sync::Arc,
};

use crate::Indexing::Background::Max::BackgroundIndexerContext::MaxBackgroundIndexerContext as BackgroundIndexerContext;
use crate::Indexing::Background::ReactorIndexer::{
	Entry::Start::Fn as Start,
	View::{
		Index_Settings::Struct as Index_Settings,
		Options::Struct as Options,
	},
};
use crate::dev_log;
