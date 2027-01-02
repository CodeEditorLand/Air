//! # LibraryAir::Binary::Address::ResolveDaemonAddress: resolve the address CLI commands should connect to

/// Resolve the address CLI commands should connect to.
///
/// Precedence: `AIR_DAEMON_ADDRESS`, the running daemon's state file, the
/// configured `gRPC.BindAddress` (with the recorded `--Config` path when
/// available), then `DefaultBindAddress`. A wildcard bind address (`0.0.0.0`
/// or `[::]`) is mapped to the matching loopback address for the client.
pub(crate) async fn Fn() -> String {
	if let Some(Address) =
		Hosted::Environment::Read::String("AIR_DAEMON_ADDRESS")
	{
		let Address = Address.trim();

		if !Address.is_empty() {
			return NormalizeClientAddress(Address);
		}
	}

	let mut StateConfigPath: Option<String> = None;

	if let Some(State) = ReadDaemonState() {
		StateConfigPath = A!(State |> Key("config_path") |> Texted)
			.map(|Value| Value.trim().to_string())
			.filter(|Value| !Value.is_empty());

		if let Some(Address) = A!(State |> Key("bind_address") |> Texted) {
			let Address = Address.trim();

			if !Address.is_empty() {
				let Normalized = NormalizeClientAddress(Address);

				if DaemonReachable(&Normalized).await {
					return Normalized;
				}

				// Stale state file from a crashed daemon: drop it so later
				// invocations do not keep probing the dead address.
				if let Some(Path) = DaemonStateFilePath() {
					let _ = std::fs::remove_file(Path);
				}
			}
		}
	}

	let ConfigPath = StateConfigPath.or_else(DaemonConfigPathFromState);

	if let Ok(Manager) = ConfigurationManager::New::Fn(ConfigPath) {
		if let Ok(Config) = Manager.LoadConfiguration().await {
			let Address = Config.gRPC.BindAddress.trim();

			if !Address.is_empty() {
				return NormalizeClientAddress(Address);
			}
		}
	}

	DefaultBindAddress.to_string()
}

use crate::{
	Support::State::{
		DaemonConfigPathFromState::Fn as DaemonConfigPathFromState,
		DaemonStateFilePath::Fn as DaemonStateFilePath,
		ReadDaemonState::Fn as ReadDaemonState,
	},
	*,
};
use super::{
	DaemonReachable::Fn as DaemonReachable,
	NormalizeClientAddress::Fn as NormalizeClientAddress,
};
