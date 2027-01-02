//! # LibraryAir::Updates::Manager::UpdateManager::Methods::New::FetchUpdateInfo: fetch update information from the configured update server

impl ManagerUpdateManager {
	/// Fetch update information from the configured update server.
	///
	/// Queries the server with platform, architecture, version and channel,
	/// retries up to `MaxRetries` with exponential backoff, and returns
	/// `Ok(Some)` only when the manifest version is newer than the running
	/// build.
	pub(crate) async fn FetchUpdateInfo(&self) -> Result<Option<UpdateInfo>> {
		let config = self.AppState.GetConfiguration().await.Updates.clone();

		let Channel = Self::ResolveUpdateChannel(&config.Channel);

		// Setup resilience patterns
		let retry_policy =
			crate::Resilience::Retry::RetryPolicy::RetryRetryPolicy {
				BackoffMultiplier: 2.0,

				BudgetPerMinute: 50,

				ErrorClassification: BBTreeMap::new(),

				InitialIntervalMs: 1000,

				JitterFactor: 0.1,

				MaxIntervalMs: 16000,

				MaxRetries: 3,
			};

		let _retry_manager =
			crate::Resilience::Retry::RetryManager::RetryRetryManager::new(
				retry_policy.clone(),
			);

		let circuit_breaker = crate::Resilience::CircuitBreaker::ResilienceCircuitBreaker::new(
			"updates".to_string(),

			crate::Resilience::CircuitBreakerConfig::CircuitBreakerConfiguration::default(),
		);

		let current_version = Common::Generated::BuildInfo::Version;

		let mut attempt = 0;

		loop {
			// Check circuit breaker state before attempting request
			if circuit_breaker.GetState().await
				== crate::Resilience::CircuitState::ResilienceCircuitState::Open
			{
				if !circuit_breaker.AttemptRecovery().await {
					dev_log!(
						"update",
						"warn: [UpdateManager] Circuit breaker is open, \
						 skipping update check"
					);

					return Ok(None);
				}
			}

			// Build request URL with all necessary parameters
			let update_url = format!(
				"{}/check?version={}&platform={}&arch={}&channel={}",
				config.UpdateServerURL,
				current_version,
				self.platform_config.platform,
				self.platform_config.arch,
				Channel.AsStr()
			);

			let client = crate::HTTP::SecuredClientWithTimeout::Fn(
				crate::HTTP::DNSPort::Fn(),
				Duration::from_secs(30),
			)
			.map_err(|e| {
				AirError::Network(format!(
					"Failed to create HTTP client: {}",
					e
				))
			})?;

			match client.get(&update_url).send().await {
				Ok(response) => {
					let status: reqwest::StatusCode = response.status();

					match status {
						reqwest::StatusCode::NO_CONTENT => {
							// No update available (up to date)
							circuit_breaker.RecordSuccess().await;

							dev_log!(
								"update",
								"[UpdateManager] Server reports no updates \
								 available"
							);

							return Ok(None);
						},

						status if status.is_success() => {
							// Parse update information
							match response.json::<UpdateInfo>().await {
								Ok(update_info) => {
									circuit_breaker.RecordSuccess().await;

									// Check if update is actually newer
									if UpdateManager::CompareVersions(
										current_version,
										&update_info.version,
									) < 0
									{
										dev_log!(
											"update",
											"[UpdateManager] Update \
											 available: {} -> {}",
											current_version,
											update_info.version
										);

										return Ok(Some(update_info));
									} else {
										dev_log!(
											"update",
											"[UpdateManager] Server returned \
											 same or older version: {}",
											update_info.version
										);

										return Ok(None);
									}
								},

								Err(e) => {
									circuit_breaker.RecordFailure().await;

									dev_log!(
										"update",
										"error: [UpdateManager] Failed to \
										 parse update info: {}",
										e
									);

									if attempt < retry_policy.MaxRetries {
										attempt += 1;

										sleep(Duration::from_millis(
											Hosted::Backoff::Millis::Fn(
												attempt.saturating_sub(1),
												retry_policy.InitialIntervalMs,
												u64::MAX,
											),
										))
										.await;

										continue;
									} else {
										return Err(AirError::Network(
											format!(
												"Failed to parse update info \
												 after retries: {}",
												e
											),
										));
									}
								},
							}
						},

						status => {
							circuit_breaker.RecordFailure().await;

							dev_log!(
								"update",
								"warn: [UpdateManager] Update server returned \
								 status: {}",
								status
							);

							if attempt < retry_policy.MaxRetries {
								attempt += 1;

								sleep(Duration::from_millis(
									Hosted::Backoff::Millis::Fn(
										attempt.saturating_sub(1),
										retry_policy.InitialIntervalMs,
										u64::MAX,
									),
								))
								.await;

								continue;
							} else {
								return Err(AirError::Network(format!(
									"Update check failed with status: {}",
									status
								)));
							}
						},
					}
				},

				Err(e) => {
					circuit_breaker.RecordFailure().await;

					dev_log!(
						"update",
						"warn: [UpdateManager] Failed to check for updates: {}",
						e
					);

					if attempt < retry_policy.MaxRetries {
						attempt += 1;

						sleep(Duration::from_millis(
							Hosted::Backoff::Millis::Fn(
								attempt.saturating_sub(1),
								retry_policy.InitialIntervalMs,
								u64::MAX,
							),
						))
						.await;

						continue;
					} else {
						return Err(AirError::Network(format!(
							"Failed to check for updates: {}",
							e
						)));
					}
				},
			}
		}
	}
}

use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use bbtree::unsync::BBTreeMap;
use serde::{Deserialize, Serialize};
use tokio::{
	sync::{Mutex, RwLock},
	time::sleep,
};
use md5;

use crate::{
	AirError,
	Configuration::ConfigurationManager,
	Result,
	Updates::{
		Contract::{
			PackageFormat::PackageFormat,
			PlatformConfiguration::PlatformConfiguration,
			PlatformMetadata::ContractPlatformMetadata as PlatformMetadata,
			UpdateChannel::ContractUpdateChannel as UpdateChannel,
			UpdateInfo::ContractUpdateInfoRow as UpdateInfo,
			UpdateStatus::ContractUpdateStatus as UpdateStatus,
			UpdateTelemetry::ContractUpdateTelemetry as UpdateTelemetry,
		},
		Lifecycle::{
			DownloadSession::DownloadSession,
			InstallationStatus::LifecycleInstallationStatus as InstallationStatus,
			RollbackHistory::LifecycleRollbackHistory as RollbackHistory,
			RollbackState::LifecycleRollbackState as RollbackState,
		},
		Manager::UpdateManager::{
			ManagerUpdateManager,
			ManagerUpdateManager as UpdateManager,
		},
	},
	dev_log,
};
