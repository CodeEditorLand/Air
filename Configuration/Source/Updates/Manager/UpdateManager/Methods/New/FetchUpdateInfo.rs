use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};
use bbtree::BBTreeMap;
use serde::{Deserialize, Serialize};
use tokio::{
	sync::{Mutex, RwLock},
	time::sleep,
};
use sha2::{Digest, Sha256};
use uuid::Uuid;
use md5;
use crate::AirError;
use crate::ApplicationState::ApplicationState::Struct;
use crate::Configuration::ConfigurationManager;
use crate::Result;
use crate::dev_log;
use crate::Updates::Lifecycle::DownloadSession::DownloadSession;
use crate::Updates::Lifecycle::InstallationStatus::Enum as InstallationStatus;
use crate::Updates::Contract::PackageFormat::PackageFormat;
use crate::Updates::Contract::PlatformConfig::PlatformConfig;
use crate::Updates::Contract::PlatformMetadata::Struct as PlatformMetadata;
use crate::Updates::Lifecycle::RollbackHistory::Struct as RollbackHistory;
use crate::Updates::Lifecycle::RollbackState::Struct as RollbackState;
use crate::Updates::Contract::UpdateChannel::Enum as UpdateChannel;
use crate::Updates::Contract::UpdateInfo::Struct as UpdateInfo;
use crate::Updates::Contract::UpdateStatus::Struct as UpdateStatus;
use crate::Updates::Contract::UpdateTelemetry::Struct as UpdateTelemetry;
use crate::Updates::Manager::UpdateManager::Struct;
use crate::Updates::Manager::UpdateManager::Struct as UpdateManager;

impl Struct {
	/// Fetch update information from the configured update server.
	///
	/// Queries the server with platform, architecture, version and channel,
	/// retries up to `MaxRetries` with exponential backoff, and returns
	/// `Ok(Some)` only when the manifest version is newer than the running
	/// build.
	async fn FetchUpdateInfo(&self) -> Result<Option<UpdateInfo>> {
		let config = self.AppState.GetConfiguration().await.Updates.clone();

		let Channel = Self::ResolveUpdateChannel(&config.Channel);

		// Setup resilience patterns
		let retry_policy = crate::Resilience::Retry::RetryPolicy::Struct {
			BackoffMultiplier:2.0,

			BudgetPerMinute:50,

			ErrorClassification:std::collections::HashMap::new(),

			InitialIntervalMs:1000,

			JitterFactor:0.1,

			MaxIntervalMs:16000,

			MaxRetries:3,
		};

		let _retry_manager =
			crate::Resilience::Retry::RetryManager::Struct::new(retry_policy.clone());

		let circuit_breaker = crate::Resilience::CircuitBreaker::Struct::new(
			"updates".to_string(),

			crate::Resilience::CircuitBreakerConfig::Struct::default(),
		);

		let current_version = env!("CARGO_PKG_VERSION");

		let mut attempt = 0;

		loop {
			// Check circuit breaker state before attempting request
			if circuit_breaker.GetState().await
				== crate::Resilience::CircuitState::Enum::Open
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
					let status:reqwest::StatusCode = response.status();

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
											retry_policy.InitialIntervalMs
												* 2_u32.pow(attempt as u32)
													as u64,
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
									retry_policy.InitialIntervalMs
										* 2_u32.pow(attempt as u32) as u64,
								))
								.await;

								continue;
							} else {
								return Ok(None);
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
							retry_policy.InitialIntervalMs
								* 2_u32.pow(attempt as u32) as u64,
						))
						.await;

						continue;
					} else {
						return Ok(None);
					}
				},
			}
		}
	}
}
