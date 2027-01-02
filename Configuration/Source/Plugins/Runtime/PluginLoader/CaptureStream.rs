//! # LibraryAir::Plugins::Runtime::PluginLoader::CaptureStream: forwards one child stream's lines into the bounded capture ring and the `extensions` dev log until the stream closes

/// Forwards one child stream's lines into the bounded capture ring and the
/// `extensions` dev log until the stream closes.
pub fn Fn<R>(
	Stream: R,

	Tag: &'static str,

	PluginID: String,

	Output: Arc<tokio::sync::Mutex<VecDeque<String>>>,
) where
	R: tokio::io::AsyncRead + Unpin + Send + 'static, {
	Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			let mut Lines = BufReader::new(Stream).lines();

			while let Ok(Some(Line)) = Lines.next_line().await {
				let Line = match Line.char_indices().nth(Max_Output_Line_Chars)
				{
					Some((At, _)) => format!("{}…", &Line[..At]),

					None => Line,
				};

				let Entry = format!("[{Tag}] {Line}");

				dev_log!("extensions", "[Plugin {}] {}", PluginID, Entry);

				let mut Guard = Output.lock().await;

				if Guard.len() >= Max_Output_Lines {
					Guard.pop_front();
				}

				Guard.push_back(Entry);
			}
		},
	)
	.expect("Hosted::Execution spawn requires a Tokio runtime");

	use tokio::io::{AsyncBufReadExt, BufReader};
}

use std::{
	collections::VecDeque,
	path::{Path, PathBuf},
	process::Stdio,
	sync::Arc,
};

use async_trait::async_trait;

use crate::{
	AirError,
	Plugins::{
		Contract::{
			Plugin::ContractPlugin as Plugin,
			PluginHooks::ContractPluginHooks as PluginHooks,
			PluginManifest::ContractPluginManifest as PluginManifest,
			PluginMetadata::ContractPluginMetadata as PluginMetadata,
		},
		Model::PluginDiscoveryResult::ModelPluginDiscoveryResult as PluginDiscoveryResult,
		Runtime::{
			PluginLoader::{
				MaxOutputLineChars::Const as Max_Output_Line_Chars,
				MaxOutputLines::Const as Max_Output_Lines,
			},
			PluginSandboxConfig::PluginSandboxConfiguration as PluginSandboxConfig,
		},
	},
	Result,
	dev_log,
};
