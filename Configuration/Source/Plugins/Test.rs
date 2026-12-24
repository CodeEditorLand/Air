//! # LibraryAir::Plugins::Test: plugin module unit tests
//!
//! ## Contract
//!
//! - Proves: a new manager lists no plugins, `register` adds `TestPlugin` with
//!   id `test`, `start`/`stop` move it between `Running` and `Loaded`,
//!   `VersionSatisfies` accepts the three compatible pairs and rejects `0.9.0`
//!   against `1.0.0`, `PluginMessage::validate` accepts a valid message,
//!   `APIVersion` 1.0.0 is compatible with 1.1.0 and not 2.0.0,
//!   `PluginSandboxConfig::default` enables the sandbox with a 128 MB cap and
//!   no network or filesystem, and `ValidatePlugin` returns `Valid`.
//! - Refuses: nothing at this level; assertions fail the test run.
//!
//! ## Limits
//!
//! - `TestPlugin` leaks one `PluginMetadata` per `test_metadata()` call with
//!   `Box::leak`; the leak is bounded by the test run.
//!
//! Test harness: the `Test` module holds one fixture (`TestPlugin` plus
//! `test_metadata`) shared by the cases; splitting would change fixture
//! identity.

#[cfg(test)]
mod Test {

	/// Test fixture implementing `Plugin` and `PluginHooks`; its metadata comes
	/// from the leaked `test_metadata` value.
	struct TestPlugin;

	/// Return a leaked static `PluginMetadata` fixture with id `test` and
	/// version `1.0.0`.
	///
	/// Uses `Box::leak` to create static metadata.
	fn test_metadata() -> &'static PluginMetadata {
		Box::leak(Box::new(PluginMetadata {
			MaxAirVersion:None,
			MinAirVersion:"0.0.1".to_string(),
			author:"Test".to_string(),
			capabilities:vec![],
			dependencies:vec![],
			description:"A test plugin".to_string(),
			id:"test".to_string(),
			name:"Test Plugin".to_string(),
			version:"1.0.0".to_string(),
		}))
	}

	#[async_trait]
	impl PluginHooks for TestPlugin {}

	#[async_trait]
	impl Plugin for TestPlugin {
		fn metadata(&self) -> &PluginMetadata { test_metadata() }
	}

	/// Assertion: a new manager lists no plugins.
	#[tokio::test]
	async fn test_plugin_manager_creation() {
		assert!(
			PluginManager::new("0.0.1".to_string())
				.ListPlugins()
				.await
				.unwrap()
				.is_empty()
		);
	}

	/// Assertion: registering `TestPlugin` succeeds and lists one plugin with
	/// id `test`.
	#[tokio::test]
	async fn test_plugin_registration() {
		let manager = PluginManager::new("0.0.1".to_string());

		assert!(
			manager
				.register(
					Arc::new(Box::new(TestPlugin) as Box<dyn Plugin>).clone()
				)
				.await
				.is_ok()
		);

		let plugins = manager.ListPlugins().await.unwrap();

		assert_eq!(plugins.len(), 1);

		assert_eq!(plugins[0].id, "test");
	}

	/// Assertion: `start` moves the plugin to `Running` and `stop` returns it
	/// to `Loaded`.
	#[tokio::test]
	async fn test_plugin_lifecycle() {
		let manager = PluginManager::new("0.0.1".to_string());

		manager
			.register(Arc::new(Box::new(TestPlugin) as Box<dyn Plugin>).clone())
			.await
			.unwrap();

		assert!(manager.start("test").await.is_ok());

		assert_eq!(
			manager.ListPlugins().await.unwrap()[0].state,
			PluginState::Running
		);

		assert!(manager.stop("test").await.is_ok());

		assert_eq!(
			manager.ListPlugins().await.unwrap()[0].state,
			PluginState::Loaded
		);
	}

	/// Assertion: `VersionSatisfies` accepts the three compatible pairs and
	/// rejects `0.9.0` against `1.0.0`.
	#[tokio::test]
	async fn test_version_satisfaction() {
		let manager = PluginManager::new("1.0.0".to_string());

		assert!(manager.VersionSatisfies("1.0.0", "0.0.1"));

		assert!(manager.VersionSatisfies("1.2.0", "1.0.0"));

		assert!(manager.VersionSatisfies("1.0.5", "1.0.0"));

		assert!(!manager.VersionSatisfies("0.9.0", "1.0.0"));
	}

	/// Assertion: `PluginMessage::validate` accepts a message with non-empty
	/// id, sender, recipient and action.
	#[tokio::test]
	async fn test_plugin_message_validation() {
		assert!(
			PluginMessage::new(
				"sender".to_string(),
				"receiver".to_string(),
				"action".to_string(),
				serde_json::json!({}),
			)
			.validate()
			.is_ok()
		);
	}

	/// Assertion: `APIVersion` 1.0.0 is compatible with 1.1.0 and not 2.0.0.
	#[tokio::test]
	async fn test_api_version_compatibility() {
		let v1 = APIVersion { PreRelease:None, major:1, minor:0, patch:0 };

		assert!(v1.IsCompatible(&APIVersion {
			major:1,
			minor:1,
			patch:0,
			PreRelease:None
		}));

		assert!(!v1.IsCompatible(&APIVersion {
			major:2,
			minor:0,
			patch:0,
			PreRelease:None
		}));
	}

	/// Assertion: default sandbox is enabled, caps memory at 128 MB, and denies
	/// network and filesystem.
	#[tokio::test]
	async fn test_sandbox_config_default() {
		let config = PluginSandboxConfig::default();

		assert!(config.enabled);

		assert_eq!(config.MaxMemoryMb, Some(128));

		assert!(!config.NetworkAllowed);

		assert!(!config.FilesystemAllowed);
	}

	/// Assertion: `ValidatePlugin` returns `Valid` for the fixture and its
	/// metadata matches the fixture values.
	#[tokio::test]
	async fn test_plugin_metadata_validation() {
		let manager = PluginManager::new("1.0.0".to_string());

		// Directly reference TestPlugin to avoid trait bound issues
		let result = manager.ValidatePlugin(&TestPlugin);

		assert!(matches!(result, PluginValidationResult::Valid));

		// Verify the TestPlugin metadata can be accessed
		let metadata = test_metadata();

		assert_eq!(metadata.id, "test");

		assert_eq!(metadata.name, "Test Plugin");

		assert_eq!(metadata.version, "1.0.0");

		assert_eq!(metadata.author, "Test");

		assert_eq!(metadata.description, "A test plugin");
	}

	/// Assertion: `CheckAPIVersionCompatibility` accepts a missing or
	/// compatible `api:` capability and refuses an incompatible or malformed
	/// one.
	#[test]
	fn test_plugin_manager_api_version_check() {
		let manager = PluginManager::new("1.0.0".to_string());

		let mut metadata = test_metadata().clone();

		// No declared API version targets the current host API version.
		assert!(manager.CheckAPIVersionCompatibility(&metadata).is_ok());

		metadata.capabilities = vec!["api:1.1.0".to_string()];

		assert!(manager.CheckAPIVersionCompatibility(&metadata).is_ok());

		metadata.capabilities = vec!["api:2.0.0".to_string()];

		assert!(manager.CheckAPIVersionCompatibility(&metadata).is_err());

		metadata.capabilities = vec!["api:not-a-version".to_string()];

		assert!(manager.CheckAPIVersionCompatibility(&metadata).is_err());
	}

	use std::sync::Arc;

	use async_trait::async_trait;

	use crate::Plugins::Runtime::APIVersion::APIVersion::Struct as APIVersion;
use crate::Plugins::Contract::Plugin::Trait as Plugin;
use crate::Plugins::Contract::PluginHooks::Trait as PluginHooks;
use crate::Plugins::Runtime::PluginManager::Struct as PluginManager;
use crate::Plugins::Model::PluginMessage::Struct as PluginMessage;
use crate::Plugins::Contract::PluginMetadata::Struct as PluginMetadata;
use crate::Plugins::Runtime::PluginSandboxConfig::Struct as PluginSandboxConfig;
use crate::Plugins::Model::PluginState::Enum as PluginState;
use crate::Plugins::Model::PluginValidationResult::Enum as PluginValidationResult;
}
