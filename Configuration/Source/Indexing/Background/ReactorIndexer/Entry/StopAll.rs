//! # LibraryAir::Indexing::Background::ReactorIndexer::Entry::StopAll: stop background indexing through the owner stored on the context

/// Stop background indexing through the owner stored on the context. Returns
/// whether an owner handle existed (and was asked to stop).
pub async fn Fn(Context: &BackgroundIndexerContext) -> bool {
	let Some(Handle) = Context.reactor.lock().await.clone() else {
		return false;
	};

	if Handle.is_closed() || Handle.Snapshot().Closed {
		return true;
	}

	match Handle.Stop().await {
		Ok(Reply) => {
			dev_log!(
				"indexing",
				"[StartWatcher] Background indexing reactor stopped \
				 (generation {}, cancelled {})",
				Reply.Generation,
				Reply.Cancelled
			);
		},

		Err(Error) => {
			dev_log!(
				"indexing",
				"warn: [StartWatcher] Background indexing reactor stop failed: \
				 {}",
				Error
			);
		},
	}

	true
}

use crate::Indexing::Background::Max::BackgroundIndexerContext::MaxBackgroundIndexerContext as BackgroundIndexerContext;
use crate::dev_log;
