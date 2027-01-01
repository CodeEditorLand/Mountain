//! # LibraryMountain::ProcessManagement::InitializationData::ExtensionHost::ExtensionHostLanguage: extension-host language
//!
//! ## Contract
//!
//! - `Fn(<Environment>) -> String`: resolves the extension-host `appLanguage`
//!   through `Environment::Values::EnvironmentValues::GetLanguage` so Cocoon
//!   and the workbench see the same normalized language.
//!
//! ## Limits
//!
//! - Falls back to `en` on error.

/// Resolves the extension-host `appLanguage` through
/// `Environment::Values::EnvironmentValues::GetLanguage` so Cocoon and the
/// workbench see the same normalized language.
pub(crate) async fn Fn(Environment: &MountainEnvironment) -> String {
	<MountainEnvironment as Common::Environment::Values::EnvironmentValues>::GetLanguage(
		Environment,
	)
	.await
	.unwrap_or_else(|_| "en".to_string())
}

use crate::Environment::MountainEnvironment::MountainEnvironment;
