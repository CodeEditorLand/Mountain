//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::UpdateValue::PublishConfigurationChange: one mutation notification pipeline
//!
//! ## Contract
//!
//! - `Publish(<Environment>, <Change>)`: the single sink for configuration
//!   mutations that have already been merged into Mountain's live state. Emits
//!   one `sky://configuration/changed` event for the first changed key and
//!   sends one Cocoon `configuration.changed` notification carrying the full
//!   `IConfigurationInitData` snapshot and the typed `Change` (`{ keys,
//!   overrides }`).
//! - `ReloadAndPublish(<Environment>, <Change>) -> bool`: clears the
//!   parsed-settings cache, re-merges all configuration layers, and only on
//!   success calls `Publish`; returns `false` without notifying when the change
//!   has no keys or the re-merge fails.
//! - Every mutation entry point (`UpdateConfigurationValue` user/workspace/
//!   memory writes, saved-settings hooks for whole-file, rename and buffered
//!   descriptor writes) calls this module so the side effects cannot drift
//!   between paths.
//!
//! ## Limits
//!
//! - Does not write settings files and does not roll back a merge failure;
//!   `UpdateConfigurationValue` keeps its own restore-on-failure around
//!   `Loading::Fn` and calls `Publish` after a successful reload.
//! - Notification delivery failures are logged and swallowed by the sender.

/// Emits the Sky event and sends the Cocoon full-snapshot notification.
pub(crate) async fn Publish(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	Change: Change,
) {
	let Some(First) = Change.FirstKey() else {
		return;
	};

	super::EmitSkyConfigurationChanged::Fn(Environment, First);

	crate::ProcessManagement::InitializationData::Configuration::SendCocoonConfigurationChanged::Fn(
		Environment, Change,
	)
	.await;
}

/// Clears the settings cache, re-merges, and publishes the changed keys.
pub(crate) async fn ReloadAndPublish(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	Change: Change,
) -> bool {
	if Change.IsEmpty() {
		return false;
	}

	crate::Environment::ConfigurationProvider::Loading::State::ClearSettingsFileCache::Fn(
	);

	if crate::Environment::ConfigurationProvider::Loading::Load::Fn::Fn(
		Environment,
	)
	.await
	.is_err()
	{
		return false;
	}

	Publish(Environment, Change).await;

	true
}

use super::super::Runtime::Change::Change;
