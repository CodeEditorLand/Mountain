//! # LibraryMountain::ProcessManagement::InitializationData::Sandbox::SandboxLanguage: sandbox language resolution
//!
//! ## Contract
//!
//! - `Fn(<State>) -> String`: resolves the sandbox configuration `appLanguage`
//!   from the merged global configuration's `locale` setting (single-folder
//!   workspace settings and the memory layer included; multi-root
//!   workspaceFolder layers are not applied because this builder has no async
//!   environment), then the host environment, defaulting to `en`.
//!
//! ## Limits
//!
//! - Does not apply per-folder layers.

/// Resolves the sandbox configuration `appLanguage` from the merged global
/// configuration's `locale` setting (single-folder workspace settings and the
/// memory layer included; multi-root workspaceFolder layers are not applied
/// because this builder has no async environment), then the host environment,
/// defaulting to `en`.
pub(crate) fn Fn(State: &ApplicationState) -> String {
	let Configured = State
		.Configuration
		.with_memory(|Memory| {
			Memory
				.get("locale")
				.and_then(serde_json::Value::as_str)
				.map(str::to_string)
		})
		.or_else(|| {
			State.Configuration.with_global(|Global| {
				Global
					.get("locale")
					.and_then(serde_json::Value::as_str)
					.map(str::to_string)
			})
		});

	crate::Environment::MountainEnvironment::EnvironmentProvider::Identity::ResolveLanguage::Fn(
		Configured.as_deref(),
	)
}

use crate::ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState;
