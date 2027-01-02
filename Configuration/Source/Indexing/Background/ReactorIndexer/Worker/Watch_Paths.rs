//! # LibraryAir::Indexing::Background::ReactorIndexer::Worker::Watch_Paths: create the recursive watcher over the existing valid paths

/// Create the recursive watcher over the existing valid paths and return it
/// inside the report for the owner to install.
pub(super) async fn Fn(
	Context: Arc<BackgroundIndexerContext>,

	Paths: Vec<PathBuf>,

	Slot: Actor_Slot,

	Overflow: Arc<AtomicU64>,

	Generation: u64,
) -> Result<Report, String> {
	use notify::Watcher;

	let Corruption = Context.corruption_detected.clone();

	let Slot_For_Callback = Arc::clone(&Slot);

	let mut Watcher = notify::RecommendedWatcher::new(
		move |Result: std::result::Result<notify::Event, notify::Error>| {
			let Ok(Event) = Result else {
				return;
			};

			if Corruption.load(Ordering::Acquire) {
				return;
			}

			let Some(Change) = Watch::EventKindToChangeType(Event.kind) else {
				return;
			};

			let Patterns = Watch::GetDefaultIgnoredPatterns();

			let mut Changes = Vec::new();

			for Path in &Event.paths {
				if Watch::ShouldWatchPath(Path, &Patterns) {
					Changes.push(Observation { Path: Path.clone(), Change });
				}
			}

			if Changes.is_empty() {
				return;
			}

			let Some(Actor) = Slot_Lock(&Slot_For_Callback).clone() else {
				return;
			};

			match Actor.try_send(Command::Observe { Changes }) {
				Ok(()) => {},

				Err(tokio::sync::mpsc::error::TrySendError::Full(Pending)) => {
					if let Command::Observe { Changes } = Pending {
						Overflow
							.fetch_add(Changes.len() as u64, Ordering::Relaxed);
					}
				},

				Err(tokio::sync::mpsc::error::TrySendError::Closed(_)) => {},
			}
		},
		notify::Config::default(),
	)
	.map_err(|Error| format!("failed to create file watcher: {Error}"))?;

	let mut Watched = 0usize;

	let mut Skipped = 0usize;

	for Path in &Paths {
		if !Path.exists() {
			Skipped += 1;

			continue;
		}

		match Watch::ValidateWatchPath(Path) {
			Ok(()) => {
				Watcher.watch(Path, notify::RecursiveMode::Recursive).map_err(
					|Error| {
						format!(
							"failed to watch path {}: {Error}",
							Path.display()
						)
					},
				)?;

				Watched += 1;
			},

			Err(Error) => {
				dev_log!(
					"indexing",
					"warn: [StartWatcher] Skipping invalid watch path {}: {}",
					Path.display(),
					Error
				);

				Skipped += 1;
			},
		}
	}

	let mut Report = Report::Empty(Job_Kind::Watch, Generation);

	Report.Watched_Paths = Watched;

	Report.Skipped_Paths = Skipped;

	Report.Watcher = Some(Arc::new(Watcher_Slot::New(Watcher)));

	dev_log!(
		"indexing",
		"[StartWatcher] File watcher started successfully for {} paths",
		Paths.len()
	);

	Ok(Report)
}

use std::{
	path::PathBuf,
	sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	},
};

use crate::{
	Indexing::{
		Background::{
			Max::BackgroundIndexerContext::MaxBackgroundIndexerContext as BackgroundIndexerContext,
			ReactorIndexer::{
				Outcome::Report::Struct as Report,
				Protocol::{
					Command::Enum as Command,
					Observation::Struct as Observation,
				},
				Session::{
					Actor_Slot::Type as Actor_Slot,
					Slot_Lock::Fn as Slot_Lock,
					Watcher_Slot::Struct as Watcher_Slot,
				},
				Vocabulary::Job_Kind::Enum as Job_Kind,
			},
		},
		Watch,
	},
	dev_log,
};
