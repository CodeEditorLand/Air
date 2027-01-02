//! # LibraryAir::Configuration::HotReload::Config::ConfigHotReload::To::ToPathSegment: convert a serde field name to the dotted configuration-path segment used by `GetValue`/`SetConfigValue` (e.g

impl ConfigurationHotReload {
	/// Convert a serde field name to the dotted configuration-path segment used
	/// by `GetValue`/`SetConfigValue` (e.g. `gRPC` -> `grpc`, `BindAddress` ->
	/// `bind_address`).
	pub(crate) fn ToPathSegment(name: &str) -> String {
		// `gRPC` is an acronym word: its whole segment is lower-cased.
		if name == "gRPC" {
			return "grpc".to_string();
		}

		let chars: Vec<char> = name.chars().collect();

		let mut out = String::with_capacity(name.len() + 4);

		for (i, &c) in chars.iter().enumerate() {
			if c.is_uppercase() {
				let next = chars.get(i + 1).copied();

				if (i > 0
					&& ((if i > 0 { Some(chars[i - 1]) } else { None })
						.is_some_and(|p| {
							p.is_lowercase() || p.is_ascii_digit()
						})
						|| next.is_some_and(|n| n.is_lowercase())))
					&& !out.ends_with('_')
				{
					out.push('_');
				}

				for lower in c.to_lowercase() {
					out.push(lower);
				}
			} else {
				out.push(c);
			}
		}

		out
	}
}

use std::{
	path::{Path, PathBuf},
	sync::{
		Arc,
		atomic::{AtomicBool, Ordering},
	},
	time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};
use tokio::{
	fs,
	sync::{RwLock, broadcast, mpsc},
	time::sleep,
};
use notify::{
	Event,
	EventKind,
	RecommendedWatcher,
	RecursiveMode,
	Result as NotifyResult,
	Watcher,
};
use chrono::{DateTime, Utc};

use crate::{
	AirError,
	Configuration::HotReload::Config::ConfigHotReload::ConfigurationHotReload,
	Result,
	dev_log,
};
