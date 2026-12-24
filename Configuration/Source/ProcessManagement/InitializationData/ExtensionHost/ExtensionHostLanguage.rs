//! # LibraryMountain::ProcessManagement::InitializationData::ExtensionHost::ExtensionHostLanguage: extension-host language
//!
//! ## Contract
//!
//! - `Fn(<Environment>) -> String`: resolves the extension-host `appLanguage`
//!   through `Environment::Values::Trait::GetLanguage` so Cocoon and the
//!   workbench see the same normalized language.
//!
//! ## Limits
//!
//! - Falls back to `en` on error.

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Resolves the extension-host `appLanguage` through
/// `Environment::Values::Trait::GetLanguage` so Cocoon and the workbench see
/// the same normalized language.
pub(in super::super) async fn Fn(Environment:&MountainEnvironment) -> String {
	<MountainEnvironment as Common::Environment::Values::Trait>::GetLanguage(
		Environment,
	)
	.await
	.unwrap_or_else(|_| "en".to_string())
}
