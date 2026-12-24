use std::{
	collections::VecDeque,
	path::{Path, PathBuf},
	process::Stdio,
	sync::Arc,
};
use async_trait::async_trait;
use crate::AirError;
use crate::Plugins::Contract::Plugin::Trait as Plugin;
use crate::Plugins::Model::PluginDiscoveryResult::Struct as PluginDiscoveryResult;
use crate::Plugins::Contract::PluginHooks::Trait as PluginHooks;
use crate::Plugins::Contract::PluginManifest::Struct as PluginManifest;
use crate::Plugins::Contract::PluginMetadata::Struct as PluginMetadata;
use crate::Plugins::Runtime::PluginSandboxConfig::Struct as PluginSandboxConfig;
use crate::Result;
use crate::dev_log;
use crate::Plugins::Runtime::PluginLoader::MaxOutputLineChars::Const as Max_Output_Line_Chars;
use crate::Plugins::Runtime::PluginLoader::MaxOutputLines::Const as Max_Output_Lines;

/// Forwards one child stream's lines into the bounded capture ring and the
/// `extensions` dev log until the stream closes.
pub fn Fn<R>(
	Stream:R,

	Tag:&'static str,

	PluginID:String,

	Output:Arc<tokio::sync::Mutex<VecDeque<String>>>,
) where
	R: tokio::io::AsyncRead + Unpin + Send + 'static, {
	use tokio::io::{AsyncBufReadExt, BufReader};

	tokio::spawn(async move {
		let mut Lines = BufReader::new(Stream).lines();

		while let Ok(Some(Line)) = Lines.next_line().await {
			let Line = match Line.char_indices().nth(Max_Output_Line_Chars) {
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
	});
}
