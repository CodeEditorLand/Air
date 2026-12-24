impl Struct {
	/// Run the hard-coded recovery function for `ServiceName` under
	/// `RecoveryTimeoutSec`, logging success, failure or timeout.
	///
	/// An unknown service name logs a warning and succeeds.
	pub(in crate::HealthCheck::Manager::HealthCheckManager) async fn PerformRecoveryAction(&self, ServiceName:&str) {
		dev_log!(
			"lifecycle",
			"[HealthCheck] Performing recovery action for {}",
			ServiceName
		);

		let RecoveryTimeout =
			tokio::time::Duration::from_secs(self.config.RecoveryTimeoutSec);

		match tokio::time::timeout(RecoveryTimeout, async {
			match ServiceName {
				"authentication" => self.RestartAuthenticationService().await,
				"updates" => self.RestartUpdatesService().await,
				"downloader" => self.RestartDownloaderService().await,
				"indexing" => self.RestartIndexingService().await,
				"grpc" => self.RestartgRPCService().await,
				"connections" => self.ResetConnectionsService().await,
				_ => {
					dev_log!(
						"lifecycle",
						"warn: [HealthCheck] No specific recovery action for \
						 {}",
						ServiceName
					);

					Ok(())
				},
			}
		})
		.await
		{
			Ok(Ok(())) => {
				dev_log!(
					"lifecycle",
					"[HealthCheck] Recovery action completed successfully for \
					 {}",
					ServiceName
				);
			},

			Ok(Err(e)) => {
				dev_log!(
					"lifecycle",
					"warn: [HealthCheck] Recovery action failed for {}: {:?}",
					ServiceName,
					e
				);
			},

			Err(_) => {
				dev_log!(
					"lifecycle",
					"warn: [HealthCheck] Recovery action timed out for {}",
					ServiceName
				);
			},
		}
	}
}

use std::sync::{Arc, OnceLock};
use bbtree::BBTreeMap;
use tokio::sync::RwLock;
use crate::AirError;
use crate::ApplicationState::ApplicationState::Struct as ApplicationState;
use crate::ApplicationState::ServiceStatus::Enum as ServiceStatus;
use crate::Result;
use crate::Utility;
use crate::dev_log;
use crate::HealthCheck::Record::HealthCheckConfig::Struct as HealthCheckConfig;
use crate::HealthCheck::Contract::HealthCheckLevel::Enum as HealthCheckLevel;
use crate::HealthCheck::Record::HealthCheckRecord::Struct as HealthCheckRecord;
use crate::HealthCheck::Record::HealthStatistics::Struct as HealthStatistics;
use crate::HealthCheck::Contract::HealthStatus::Enum as HealthStatus;
use crate::HealthCheck::Record::RecoveryAction::Struct as RecoveryAction;
use crate::HealthCheck::Record::ServiceHealth::Struct as ServiceHealth;
use crate::HealthCheck::Manager::HealthCheckManager::Struct;
