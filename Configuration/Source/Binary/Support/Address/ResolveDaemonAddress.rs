/// Resolve the address CLI commands should connect to.
///
/// Precedence: `AIR_DAEMON_ADDRESS`, the running daemon's state file, the
/// configured `gRPC.BindAddress` (with the recorded `--Config` path when
/// available), then `DefaultBindAddress`. A wildcard bind address (`0.0.0.0`
/// or `[::]`) is mapped to the matching loopback address for the client.
pub(crate) async fn Fn() -> String {
	if let Ok(Address) = env::var("AIR_DAEMON_ADDRESS") {
		let Address = Address.trim();

		if !Address.is_empty() {
			return NormalizeClientAddress(Address);
		}
	}

	let mut StateConfigPath:Option<String> = None;

	if let Some(State) = ReadDaemonState() {
		StateConfigPath = State
			.get("config_path")
			.and_then(|Value| Value.as_str())
			.map(|Value| Value.trim().to_string())
			.filter(|Value| !Value.is_empty());

		if let Some(Address) =
			State.get("bind_address").and_then(|Value| Value.as_str())
		{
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

use crate::*;
use super::DaemonReachable::Fn as DaemonReachable;
use super::NormalizeClientAddress::Fn as NormalizeClientAddress;
use crate::Support::State::DaemonConfigPathFromState::Fn as DaemonConfigPathFromState;
use crate::Support::State::DaemonStateFilePath::Fn as DaemonStateFilePath;
use crate::Support::State::ReadDaemonState::Fn as ReadDaemonState;
